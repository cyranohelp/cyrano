use super::AiProviderPageText;

pub(crate) const GERMAN: AiProviderPageText = AiProviderPageText {
    title: "KI-Anbieter",
    provider_label: "Anbieter",
    provider_cyrano: "Cyrano",
    provider_openai: "OpenAI",
    provider_gemini: "Google Gemini",
    provider_key_label: "Schlüssel",
    provider_key_load_problem: "Der Schlüsselbund des Systems konnte nicht gelesen werden, deshalb lässt sich der \
                                Schlüssel hier nicht bearbeiten.",
    provider_key_checking: "Schlüssel wird geprüft…",
    provider_key_accepted: "Der Schlüssel funktioniert",
    provider_key_refused: "Der Schlüssel funktioniert nicht",
    provider_key_unknown: "Der Schlüssel kann nicht geprüft werden",
    provider_key_help: "Wie erstelle ich einen Schlüssel?",
    sign_in: "Anmelden",
    sign_in_hint: "Melden Sie sich an, um Cyrano zu nutzen: Der Browser öffnet sich.",
    sign_in_waiting: "Schließen Sie die Anmeldung im Browser ab…",
    sign_in_failed: "Die Anmeldung hat nicht geklappt. Versuchen Sie es noch einmal.",
    sign_out: "Abmelden",
    checking_account: "Konto wird geprüft…",
    email_label: "E-Mail",
    plan_label: "Tarif",
    plan_none: "Kein Tarif",
    plan_beta: "Private Beta",
    usage_label: "Diesen Monat",
    usage_template: "{percent}\u{a0}% verbraucht",
    no_plan_hint: "Geben Sie einen Einladungscode ein, um Cyrano zu nutzen.",
    allowance_used_up_hint: "Das Kontingent für diesen Monat ist aufgebraucht: Ab nächstem Monat hilft Cyrano \
                             wieder.",
    invitation_label: "Einladungscode",
    redeem: "Einlösen",
    unknown_invitation: "Dieser Einladungscode ist ungültig.",
    unreachable: "Cyrano ist nicht erreichbar. Prüfen Sie die Internetverbindung.",
    desktop_app_outdated: "Diese Version von Cyrano funktioniert nicht mehr: Laden Sie die neue Version auf \
                           cyrano.help herunter.",
    try_again: "Erneut versuchen",
};
