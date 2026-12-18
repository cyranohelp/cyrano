use super::SpokenText;

// French puts a no-break space before "!", "?" and ":", as the panel writes them.
pub(super) const FRENCH: SpokenText = SpokenText {
    not_heard: "Je n’ai pas bien entendu. Réessayons\u{a0}: parlez lentement, près de l’ordinateur.",
    still_looking: "Un instant, je regarde encore l’écran\u{a0}: attendez ma réponse.",
    cannot_help: "Là, je ne peux pas vous aider. Essayez de me le demander autrement.",
    done: "C’est fait\u{a0}!",
    caution_warning: "Attention.",
    manual_step_next_hint_template: "Quand vous avez terminé, appuyez sur {next_button_label}.",
    click_step_next_hint_template: "Quand vous avez cliqué, appuyez sur mon bouton {next_button_label}.",
    one_suggested_action_template: "{label}\u{a0}?",
    two_suggested_actions_template: "{first}, ou {second}\u{a0}?",
    allowance_exhausted: "Le forfait de ce mois est épuisé. Je pourrai de nouveau vous aider le mois prochain.",
    desktop_app_outdated: "Cette version de Cyrano ne fonctionne plus. Téléchargez la nouvelle sur cyrano.help.",
    signed_out: "Vous devez vous reconnecter dans les réglages de Cyrano.",
    no_plan: "Votre compte n’a pas de forfait. Saisissez un code d’invitation dans les réglages de Cyrano.",
    conversation_expired: "Trop de temps s’est écoulé. Reposez-moi la question.",
    provider_key_refused: "Le fournisseur d’IA a refusé votre clé. Vérifiez-la dans les réglages de Cyrano.",
    reasoning_level_refused: "Le fournisseur d’IA n’accepte pas le niveau de raisonnement choisi pour ce modèle. Choisissez-en un autre dans les réglages de Cyrano.",
    screen_not_shared: "Je ne vois pas l’écran. Pour vous aider, je dois le voir : réessayez et partagez-le.",
    other_screen_shared: "Je vois l’autre écran. Réessayez et choisissez l’écran où je me trouve.",
    other: "Un problème est survenu. Réessayez dans un instant.",
};
