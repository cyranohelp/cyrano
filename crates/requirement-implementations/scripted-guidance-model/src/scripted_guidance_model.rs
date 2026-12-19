use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use cyrano_ai_support_session::{
    Guidance, GuidanceConversation, GuidanceInLanguage, GuidanceModel, GuidanceQuery, Language, Pending,
    RequirementError,
};

/// Gives the scripted answers in order, whichever conversation asks, and
/// records the conversations it starts with the queries each receives.
/// Without answers left, it fails.
#[derive(Clone, Default)]
pub struct ScriptedGuidanceModel {
    script: Arc<Mutex<Script>>,
    delay: Duration,
    /// The answers that each conversation gives from its first, in place of
    /// the ones pushed, if any.
    answers_of_each_conversation: Option<Vec<Guidance>>,
}

#[derive(Default)]
struct Script {
    answers: VecDeque<Result<ScriptedGuidance, RequirementError>>,
    /// The queries of each conversation started, in the order they started.
    conversations: Vec<Vec<GuidanceQuery>>,
    /// How many times a conversation was told that its request was
    /// completed.
    requests_completed: usize,
    /// How many conversations were dropped.
    conversations_dropped: usize,
}

/// Scripted guidance, and the language it is written in: `None` for the
/// language each query asks for.
struct ScriptedGuidance {
    guidance: Guidance,
    language: Option<Language>,
}

impl ScriptedGuidanceModel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Answers only after `delay`, like a real model.
    pub fn with_delay(delay: Duration) -> Self {
        ScriptedGuidanceModel { delay, ..Self::default() }
    }

    /// Gives `guidance` in order to every conversation, each from the first,
    /// written in the language that its query asks for, after `delay`: an AI
    /// support session starts the script over, however the last one ended.
    pub fn answering_each_conversation_with(guidance: Vec<Guidance>, delay: Duration) -> Self {
        ScriptedGuidanceModel { delay, answers_of_each_conversation: Some(guidance), ..Self::default() }
    }

    /// Guidance written in the language that its query asks for.
    pub fn push_guidance(&self, guidance: Guidance) {
        lock(&self.script).answers.push_back(Ok(ScriptedGuidance { guidance, language: None }));
    }

    /// Guidance written in `language`, as for a request said in it.
    pub fn push_guidance_in(&self, language: Language, guidance: Guidance) {
        lock(&self.script).answers.push_back(Ok(ScriptedGuidance { guidance, language: Some(language) }));
    }

    pub fn push_failure(&self, requirement_error: RequirementError) {
        lock(&self.script).answers.push_back(Err(requirement_error));
    }

    /// The queries of every conversation, in the order they were received.
    pub fn guidance_queries(&self) -> Vec<GuidanceQuery> {
        lock(&self.script).conversations.concat()
    }

    /// The queries of each conversation started, in the order they started.
    pub fn conversations(&self) -> Vec<Vec<GuidanceQuery>> {
        lock(&self.script).conversations.clone()
    }

    /// How many times a conversation was told that its request was
    /// completed.
    pub fn requests_completed(&self) -> usize {
        lock(&self.script).requests_completed
    }

    /// How many conversations were dropped, as each is when its AI support
    /// session ends: a real model's conversation then forgets its queries.
    pub fn conversations_dropped(&self) -> usize {
        lock(&self.script).conversations_dropped
    }
}

impl GuidanceModel for ScriptedGuidanceModel {
    fn start_conversation(&self) -> Box<dyn GuidanceConversation> {
        let mut script = lock(&self.script);
        script.conversations.push(Vec::new());
        let conversation_index = script.conversations.len() - 1;
        Box::new(ScriptedGuidanceConversation {
            script: Arc::clone(&self.script),
            delay: self.delay,
            conversation_index,
            own_answers: self.answers_of_each_conversation.clone().map(VecDeque::from),
        })
    }
}

struct ScriptedGuidanceConversation {
    script: Arc<Mutex<Script>>,
    delay: Duration,
    conversation_index: usize,
    /// What is left of the answers of each conversation, if the model has
    /// them: else the conversation gives the ones pushed.
    own_answers: Option<VecDeque<Guidance>>,
}

impl GuidanceConversation for ScriptedGuidanceConversation {
    fn request_guidance(
        &mut self,
        guidance_query: GuidanceQuery,
    ) -> Pending<Result<GuidanceInLanguage, RequirementError>> {
        let mut script = lock(&self.script);
        let asked_language = guidance_query.language;
        script.conversations[self.conversation_index].push(guidance_query);
        let scripted_answer = match &mut self.own_answers {
            Some(own_answers) => {
                own_answers.pop_front().map(|guidance| Ok(ScriptedGuidance { guidance, language: None }))
            }
            None => script.answers.pop_front(),
        };
        let answer = scripted_answer
            .unwrap_or_else(|| Err(RequirementError::new("the scripted guidance model has no more answers")))
            .map(|scripted_guidance| GuidanceInLanguage {
                guidance: scripted_guidance.guidance,
                language: scripted_guidance.language.unwrap_or(asked_language),
                query_tokens: None,
            });
        if self.delay.is_zero() {
            Pending::ready(answer)
        } else {
            let delay = self.delay;
            Pending::spawn(move || {
                thread::sleep(delay);
                answer
            })
        }
    }

    fn note_request_completed(&mut self) {
        lock(&self.script).requests_completed += 1;
    }
}

impl Drop for ScriptedGuidanceConversation {
    fn drop(&mut self) {
        lock(&self.script).conversations_dropped += 1;
    }
}

fn lock(script: &Mutex<Script>) -> MutexGuard<'_, Script> {
    script.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use cyrano_ai_support_session::{Guidance, GuidanceModel, GuidanceQuery, Language, QueryReason, Screenshot};

    use super::ScriptedGuidanceModel;

    #[test]
    fn a_conversation_started_after_another_gets_the_answers_of_each_conversation_from_the_first() {
        // Setup SUT
        let guidance_model = ScriptedGuidanceModel::answering_each_conversation_with(
            vec![Guidance::Wait, Guidance::CannotHelp],
            Duration::ZERO,
        );
        let mut first_conversation = guidance_model.start_conversation();
        first_conversation.request_guidance(GuidanceQuery {
            reason: QueryReason::WaitOver,
            screenshot: Screenshot { width: 1, height: 1, rgba: vec![0; 4].into(), scale_factor: 1.0 },
            language: Language::Italian,
        });

        // Exercise
        let mut second_conversation = guidance_model.start_conversation();
        let guidance_in_language = second_conversation
            .request_guidance(GuidanceQuery {
                reason: QueryReason::WaitOver,
                screenshot: Screenshot { width: 1, height: 1, rgba: vec![0; 4].into(), scale_factor: 1.0 },
                language: Language::Italian,
            })
            .wait();

        // Verify
        assert_eq!(guidance_in_language.map(|answer| answer.map(|answer| answer.guidance)), Some(Ok(Guidance::Wait)));
    }
}
