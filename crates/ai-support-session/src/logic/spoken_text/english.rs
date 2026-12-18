use super::SpokenText;

pub(super) const ENGLISH: SpokenText = SpokenText {
    not_heard: "I didn't catch that. Let's try again: speak slowly, close to the computer.",
    still_looking: "One moment, I'm still looking at the screen: wait for my answer.",
    cannot_help: "I can't help you with this. Try asking me another way.",
    done: "Done!",
    caution_warning: "Careful.",
    manual_step_next_hint_template: "When you're done, press {next_button_label}.",
    click_step_next_hint_template: "When you've clicked, press my {next_button_label} button.",
    one_suggested_action_template: "{label}?",
    two_suggested_actions_template: "{first}, or {second}?",
    allowance_exhausted: "This month's allowance is used up. I can help you again next month.",
    desktop_app_outdated: "This version of Cyrano no longer works. Download the new one from cyrano.help.",
    signed_out: "You need to sign in again, in Cyrano's settings.",
    no_plan: "Your account has no plan. Enter an invitation code in Cyrano's settings.",
    conversation_expired: "Too much time has passed. Please ask me again.",
    provider_key_refused: "The AI provider refused your key. Check it in Cyrano's settings.",
    reasoning_level_refused: "The AI provider does not accept the reasoning level chosen for this model. Choose another in Cyrano's settings.",
    screen_not_shared: "I can't see the screen. To help you, I need to see it: please try again and share it.",
    other_screen_shared: "I see the other screen. Please try again and choose the screen where I am.",
    other: "Something went wrong. Please try again in a moment.",
};
