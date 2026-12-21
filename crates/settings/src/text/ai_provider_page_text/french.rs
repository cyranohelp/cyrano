use super::AiProviderPageText;

// "Forfait", as French phone plans are called, names the plan; its allowance
// is "le forfait de ce mois", as a French speaker says of a phone plan's.
pub(crate) const FRENCH: AiProviderPageText = AiProviderPageText {
    title: "Fournisseur d’IA",
    provider_label: "Fournisseur",
    provider_cyrano: "Cyrano",
    provider_openai: "OpenAI",
    provider_gemini: "Google Gemini",
    provider_key_label: "Clé",
    provider_key_load_problem: "Impossible de lire le trousseau du système\u{a0}: la clé ne peut donc pas être \
                                modifiée ici.",
    provider_key_checking: "Vérification de la clé…",
    provider_key_accepted: "La clé fonctionne",
    provider_key_refused: "La clé ne fonctionne pas",
    provider_key_unknown: "Impossible de vérifier la clé",
    provider_key_help: "Comment créer une clé\u{a0}?",
    sign_in: "Se connecter",
    sign_in_hint: "Connectez-vous pour utiliser Cyrano\u{a0}: le navigateur va s’ouvrir.",
    sign_in_waiting: "Terminez la connexion dans le navigateur…",
    sign_in_failed: "La connexion a échoué. Réessayez.",
    sign_out: "Se déconnecter",
    checking_account: "Vérification du compte…",
    email_label: "E-mail",
    plan_label: "Forfait",
    plan_none: "Aucun forfait",
    plan_beta: "Bêta privée",
    usage_label: "Ce mois-ci",
    usage_template: "{percent}\u{a0}% utilisé",
    no_plan_hint: "Saisissez un code d’invitation pour commencer à utiliser Cyrano.",
    allowance_used_up_hint: "Le forfait de ce mois est épuisé\u{a0}: Cyrano pourra de nouveau vous aider le mois \
                             prochain.",
    invitation_label: "Code d’invitation",
    redeem: "Utiliser le code",
    unknown_invitation: "Ce code d’invitation n’est pas valide.",
    unreachable: "Impossible de joindre Cyrano. Vérifiez la connexion à Internet.",
    desktop_app_outdated: "Cette version de Cyrano ne fonctionne plus\u{a0}: téléchargez la nouvelle sur \
                           cyrano.help.",
    try_again: "Réessayer",
};
