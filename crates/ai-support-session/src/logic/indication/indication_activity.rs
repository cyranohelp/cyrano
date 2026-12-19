use crate::logic::activity::Activity;
use crate::logic::click_watch::ClickWatch;
use crate::logic::indication::IndicationPage;
use crate::logic::looking::{self, Look};
use crate::logic::{Context, spoken_text, transitions};
use crate::{Indication, QueryReason, Step};

/// An indication is shown. Close, or the user's next click anywhere but on
/// the panel, which means he has seen it and goes on with the screen, ends
/// the AI support session; where his clicks cannot be seen, only Close does,
/// and so while the pointer observer's polls fail: Close is always on the
/// panel, so nothing changes when they keep failing.
/// Accepting one of its suggested actions, or asking a follow-up with the
/// shortcut, goes on in the same conversation.
pub(crate) struct IndicationActivity {
    pub(crate) indication: Indication,
    click_watch: ClickWatch,
    /// The page of the indication that the panel shows, which the voice
    /// reads: the only one of a short indication. `None` until the panel
    /// says which it shows.
    shown_page: Option<IndicationPage>,
}

impl IndicationActivity {
    /// Shows `indication`. The voice says it once the panel says which page
    /// of it it shows, which it does at once: a long indication pages, and
    /// the voice reads only the page shown.
    pub(crate) fn begin(indication: Indication) -> Activity {
        Activity::Indication(IndicationActivity { indication, click_watch: ClickWatch::default(), shown_page: None })
    }

    pub(crate) fn advance(mut self, context: &mut Context) -> Activity {
        if self.click_watch.click_outside_panel(context).is_none() {
            return Activity::Indication(self);
        }
        transitions::stop_speaking_and_return_to_idle(context)
    }

    /// Shows the indication again after a helper call rang in its place. Its
    /// clicks are watched anew: a press made before it rang, or while it
    /// rang, does not end it.
    pub(crate) fn resume(mut self) -> Activity {
        self.click_watch = ClickWatch::default();
        Activity::Indication(self)
    }

    pub(crate) fn repeat(self, context: &mut Context) -> Activity {
        let language = context.spoken_language();
        let indication = &self.indication;
        let spoken_text = match &self.shown_page {
            None => spoken_text::indication(
                language,
                &indication.text,
                indication.detail.as_deref(),
                indication.caution_level,
                &indication.suggested_actions,
            ),
            // The text stays on every page, but is said with the first only.
            Some(shown_page) => spoken_text::indication_page(
                language,
                (shown_page.page_index == 0).then_some(indication.text.as_str()),
                shown_page.detail_page.as_deref(),
                indication.caution_level,
                if shown_page.page_index + 1 == shown_page.page_count { &indication.suggested_actions } else { &[] },
            ),
        };
        context.speak(&spoken_text);
        Activity::Indication(self)
    }

    /// Reads `indication_page`, which the panel shows now, in place of what
    /// it read before, if anything.
    pub(crate) fn show_page(mut self, indication_page: IndicationPage, context: &mut Context) -> Activity {
        self.shown_page = Some(indication_page);
        self.repeat(context)
    }

    /// Guides the user through the request of the suggested action of
    /// `index`, which becomes the AI support session's, in the same
    /// conversation; without one, nothing changes. Its first step, when the
    /// answer gave one, shows at once; otherwise the desktop app looks again.
    pub(crate) fn accept_suggested_action(mut self, index: usize, context: &mut Context) -> Activity {
        if index >= self.indication.suggested_actions.len() {
            return Activity::Indication(self);
        }
        let suggested_action = self.indication.suggested_actions.swap_remove(index);
        let request = suggested_action.request;
        context.stop_speaking();
        context.record.request = Some(request.clone());
        // Where the user's clicks cannot be seen, only Close ends the
        // indication, and the screen may have changed meanwhile; so it may
        // through the keyboard.
        let first_step = suggested_action.first_step.filter(|_| {
            context.requirements.pointer_observer.is_some() && !looking::key_pressed_since_the_look(context)
        });
        match first_step {
            Some(first_step) => {
                context.record.accepted_suggested_action = Some(request);
                transitions::begin_step(Step::Click(first_step), context)
            }
            None => {
                context.record.next_query_reason = Some(QueryReason::SuggestedActionAccepted(request));
                looking::begin(Look::NewRequest, context)
            }
        }
    }
}
