use super::SpokenText;

pub(super) const GERMAN: SpokenText = SpokenText {
    not_heard: "Das habe ich nicht verstanden. Versuchen wir es noch einmal: Sprechen Sie langsam und nah am Computer.",
    still_looking: "Einen Moment, ich schaue mir den Bildschirm noch an: Warten Sie auf meine Antwort.",
    cannot_help: "Dabei kann ich Ihnen nicht helfen. Versuchen Sie es mit anderen Worten.",
    done: "Geschafft!",
    caution_warning: "Vorsicht.",
    manual_step_next_hint_template: "Wenn Sie fertig sind, klicken Sie auf „{next_button_label}“.",
    click_step_next_hint_template: "Wenn Sie geklickt haben, klicken Sie auf meine Schaltfläche „{next_button_label}“.",
    one_suggested_action_template: "{label}?",
    two_suggested_actions_template: "{first}, oder {second}?",
    allowance_exhausted: "Das Kontingent für diesen Monat ist aufgebraucht. Nächsten Monat kann ich Ihnen wieder \
                          helfen.",
    desktop_app_outdated: "Diese Version von Cyrano funktioniert nicht mehr. Laden Sie die neue Version auf \
                           cyrano.help herunter.",
    signed_out: "Sie müssen sich in den Einstellungen von Cyrano erneut anmelden.",
    no_plan: "Ihr Konto hat keinen Tarif. Geben Sie in den Einstellungen von Cyrano einen Einladungscode ein.",
    conversation_expired: "Es ist zu viel Zeit vergangen. Bitte fragen Sie mich noch einmal.",
    provider_key_refused: "Der KI-Anbieter hat Ihren Schlüssel abgelehnt. Prüfen Sie ihn in den Einstellungen von \
                           Cyrano.",
    reasoning_level_refused: "Der KI-Anbieter akzeptiert den gewählten Denkaufwand für dieses Modell nicht. Wählen Sie in den Einstellungen von Cyrano einen anderen.",
    screen_not_shared: "Ich sehe den Bildschirm nicht. Um Ihnen zu helfen, muss ich ihn sehen: Bitte versuchen Sie es noch einmal und geben Sie ihn frei.",
    other_screen_shared: "Ich sehe den anderen Bildschirm. Bitte versuchen Sie es noch einmal und wählen Sie den Bildschirm, auf dem ich bin.",
    other: "Etwas ist schiefgelaufen. Bitte versuchen Sie es gleich noch einmal.",
};
