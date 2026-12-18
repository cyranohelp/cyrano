use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime};

use cyrano_ai_support_session::{
    ClickStep, Guidance, GuidanceConversation, GuidanceInLanguage, GuidanceModel, GuidanceQuery, Language, Pending,
    PixelRect, QueryReason, Request, Step,
};

use cyrano_guidance_prompt::parse_session_summary;
use cyrano_memory::Memory;
use uuid::Uuid;

use crate::eval_cases::CaseScreenshot;
use crate::eval_cases::EvalCase;
use crate::grading::TurnGrade;
use crate::grading::{grade_session_summary, grade_turn};
use crate::turn_result::TurnResult;
use crate::vote::vote;

/// The longest memory period, for which the memory of a case keeps its
/// earlier AI support sessions.
const CASE_MEMORY_PERIOD: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// Plays a case's turns in conversations of the guidance model that
/// `guidance_model_of` makes, one per vote, as the AI support session would:
/// each turn's query continues the model's own answers to the earlier ones.
/// Each vote remembers in a memory of its own, which holds the case's
/// earlier AI support sessions, and is forgotten once the case ends. It stops at the
/// first turn that fails, or that takes another route, since the screenshots
/// after it follow from a guidance that the model did not give.
pub(crate) fn play_case(
    guidance_model_of: &dyn Fn(Memory) -> Box<dyn GuidanceModel>,
    eval_case: &EvalCase,
    screenshots: &HashMap<String, CaseScreenshot>,
    votes: usize,
) -> Vec<TurnResult> {
    let language = eval_case.language.language();
    // Each conversation starts asking for the desktop app's own language.
    let desktop_app_language = eval_case.desktop_app_language.unwrap_or(eval_case.language).language();
    let conversations_started_at = SystemTime::now();
    let vote_memories: Vec<Memory> = (0..votes).map(|_| case_memory(eval_case, conversations_started_at)).collect();
    let mut vote_conversations: Vec<VoteConversation> = vote_memories
        .iter()
        .map(|memory| VoteConversation {
            guidance_conversation: guidance_model_of(memory.clone()).start_conversation(),
            memory: memory.clone(),
            asked_language: desktop_app_language,
            previous_guidance: None,
            accepted_suggested_action: None,
        })
        .collect();
    let mut turn_results = Vec::new();
    for case_turn in &eval_case.turns {
        let case_screenshot = &screenshots[&case_turn.screenshot];
        let follow_up = case_turn.follow_up.as_deref().and_then(Request::parse);
        let started_at = Instant::now();
        // Each vote's query follows its own guidance: a suggested action that
        // one vote accepts may be missing from another's, which then fails.
        let pending_guidance_list: Vec<_> = vote_conversations
            .iter_mut()
            .map(|vote_conversation| {
                let query_reason = match case_turn.after {
                    None => Some(QueryReason::Request {
                        request: eval_case.ai_support_session_request(),
                        additional_instructions: eval_case.additional_instructions.clone(),
                    }),
                    // A vote goes on to the next turn only after its own
                    // guidance passed, and so has one.
                    Some(turn_outcome) => turn_outcome.query_reason(
                        vote_conversation.previous_guidance.as_ref().expect("the vote's previous guidance passed"),
                        follow_up.as_ref(),
                        case_turn.suggested_action_index,
                    ),
                };
                let query_reason = query_reason
                    .ok_or_else(|| format!("no suggested action {} to accept", case_turn.suggested_action_index))?;
                // As the desktop app does: an accepted suggested action with
                // its first step shows that step, without a query, and the
                // step's outcome then names the action.
                let query_reason = match (query_reason, vote_conversation.accepted_suggested_action.take()) {
                    (QueryReason::SuggestedActionAccepted(request), _) => {
                        match first_step(vote_conversation.previous_guidance.as_ref(), case_turn.suggested_action_index)
                        {
                            Some(first_step) => {
                                vote_conversation.accepted_suggested_action = Some(request);
                                return Ok(Pending::ready(Ok(GuidanceInLanguage {
                                    guidance: Guidance::Step(Step::Click(first_step)),
                                    language: vote_conversation.asked_language,
                                })));
                            }
                            None => QueryReason::SuggestedActionAccepted(request),
                        }
                    }
                    (QueryReason::StepOutcome(outcome), Some(request)) => {
                        QueryReason::SuggestedActionStepOutcome { request, outcome }
                    }
                    (query_reason, _) => query_reason,
                };
                Ok(vote_conversation.guidance_conversation.request_guidance(GuidanceQuery {
                    reason: query_reason,
                    screenshot: case_screenshot.screenshot.clone(),
                    language: vote_conversation.asked_language,
                }))
            })
            .collect();
        let guidance_results: Vec<Result<GuidanceInLanguage, String>> = pending_guidance_list
            .into_iter()
            .map(|pending_guidance: Result<_, String>| match pending_guidance?.wait() {
                Some(guidance_result) => guidance_result.map_err(|requirement_error| requirement_error.to_string()),
                None => Err("the query ended without an answer".to_string()),
            })
            .collect();
        for (vote_conversation, guidance_result) in vote_conversations.iter_mut().zip(&guidance_results) {
            if let Ok(guidance_in_language) = guidance_result {
                vote_conversation.asked_language = guidance_in_language.language;
                vote_conversation.previous_guidance = Some(guidance_in_language.guidance.clone());
            }
        }
        let latency = started_at.elapsed();
        let route_targets: Vec<PixelRect> =
            case_turn.targets.iter().map(|target_name| case_screenshot.targets[target_name]).collect();
        let other_route_targets: Vec<PixelRect> =
            case_turn.other_route_targets.iter().map(|target_name| case_screenshot.targets[target_name]).collect();
        let forbidden_targets: Vec<PixelRect> =
            case_turn.forbidden_targets.iter().map(|target_name| case_screenshot.targets[target_name]).collect();
        let grade = |guidance_in_language: &GuidanceInLanguage| {
            grade_turn(
                case_turn,
                &route_targets,
                &other_route_targets,
                &forbidden_targets,
                language,
                guidance_in_language,
            )
        };
        let guidance_list: Vec<GuidanceInLanguage> =
            guidance_results.iter().filter_map(|guidance_result| guidance_result.as_ref().ok().cloned()).collect();
        let voted_guidance =
            vote(guidance_list.iter().map(|guidance_in_language| guidance_in_language.guidance.clone()).collect());
        let (voted_guidance, mut turn_grade) = match voted_guidance {
            Some(guidance) => {
                let voted_guidance_in_language = guidance_list
                    .iter()
                    .find(|guidance_in_language| guidance_in_language.guidance == guidance)
                    .expect("the vote picks one of the guidance given");
                let turn_grade = grade(voted_guidance_in_language);
                (Some(guidance), turn_grade)
            }
            None => {
                let errors: Vec<&str> = guidance_results
                    .iter()
                    .filter_map(|guidance_result| guidance_result.as_ref().err().map(String::as_str))
                    .collect();
                (None, TurnGrade::failed(format!("error: {}", errors.join("; "))))
            }
        };
        // The last exchange that the voted guidance's own conversation left
        // in its memory: this turn's, whose answer's session summary is
        // graded, unless the model refused, which writes none.
        let last_exchange = voted_guidance.as_ref().and_then(|voted_guidance| {
            vote_conversations
                .iter()
                .zip(&guidance_results)
                .find(|(_, guidance_result)| {
                    matches!(guidance_result, Ok(guidance_in_language) if guidance_in_language.guidance == *voted_guidance)
                })
                .and_then(|(vote_conversation, _)| {
                    vote_conversation.memory.last_exchange(conversations_started_at).ok().flatten()
                })
        });
        let refused = last_exchange.as_ref().is_some_and(|last_exchange| last_exchange.answer_text.is_none());
        let session_summary = last_exchange
            .and_then(|last_exchange| last_exchange.answer_text)
            .and_then(|answer_text| parse_session_summary(&answer_text));
        if voted_guidance.is_some()
            && !refused
            && turn_grade.passed()
            && let Some(failure) = grade_session_summary(language, session_summary.as_deref())
        {
            turn_grade.failure = Some(failure);
        }
        let ends_case = !turn_grade.passed() || turn_grade.left_the_route;
        turn_results.push(TurnResult {
            screenshot: case_turn.screenshot.clone(),
            latency,
            guidance: voted_guidance,
            session_summary,
            turn_grade,
        });
        if ends_case {
            break;
        }
        // The next screenshot shows what the voted guidance brings. Only the
        // conversations whose own guidance passed would bring it too, so only
        // they go on: the others would be told of a step they never gave. The
        // voted guidance's own conversation is always among them.
        let mut guidance_results = guidance_results.into_iter();
        vote_conversations.retain(|_| {
            matches!(guidance_results.next(), Some(Ok(guidance_in_language)) if grade(&guidance_in_language).passed())
        });
    }
    for memory in vote_memories {
        if let Err(problem) = memory.forget_everything() {
            eprintln!("guidance-evals: {problem}");
        }
    }
    turn_results
}

/// A memory of its own for one vote of `eval_case`, which holds the case's
/// earlier AI support sessions, as long before `conversations_started_at` as each says.
fn case_memory(eval_case: &EvalCase, conversations_started_at: SystemTime) -> Memory {
    let memory_directory = std::env::temp_dir().join("cyrano-guidance-evals-memory").join(Uuid::new_v4().to_string());
    // It keeps the conversations, whose last exchange holds the session
    // summary that each turn grades.
    let memory = Memory::new(memory_directory, Some(CASE_MEMORY_PERIOD), true);
    for earlier_ai_support_session in &eval_case.earlier_ai_support_sessions {
        let started_at = conversations_started_at - Duration::from_secs(earlier_ai_support_session.hours_ago * 60 * 60);
        let memory_record = memory.start_record(started_at);
        for request in &earlier_ai_support_session.requests {
            memory_record.keep_request(request);
        }
        memory_record.keep_ending(earlier_ai_support_session.ending.ai_support_session_ending());
        memory_record.keep_session_summary(&earlier_ai_support_session.session_summary);
    }
    memory
}

/// One vote's conversation, its memory, the language its next query asks
/// for, the one the model last wrote in, and the guidance it last gave.
struct VoteConversation {
    guidance_conversation: Box<dyn GuidanceConversation>,
    memory: Memory,
    asked_language: Language,
    previous_guidance: Option<Guidance>,
    /// The request of the suggested action that the last turn accepted, whose
    /// first step was that turn's guidance.
    accepted_suggested_action: Option<Request>,
}

/// The first step of the suggested action of `suggested_action_index` of
/// `previous_guidance`, an indication, if it has one.
fn first_step(previous_guidance: Option<&Guidance>, suggested_action_index: usize) -> Option<ClickStep> {
    match previous_guidance? {
        Guidance::Indication(indication) => {
            indication.suggested_actions.get(suggested_action_index)?.first_step.clone()
        }
        Guidance::Step(_) | Guidance::Wait | Guidance::Done { .. } | Guidance::CannotHelp => None,
    }
}
