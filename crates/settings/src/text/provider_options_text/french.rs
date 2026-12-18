use super::ProviderOptionsText;

pub(crate) const FRENCH: ProviderOptionsText = ProviderOptionsText {
    heading: "Options avancées",
    guidance_model_label: "Modèle",
    reasoning_level_label: "Raisonnement",
    reasoning_level_minimal: "Minimal",
    reasoning_level_low: "Faible",
    reasoning_level_medium: "Moyen",
    reasoning_level_high: "Élevé",
    reasoning_level_note: "Plus élevé\u{a0}: plus précis, mais plus lent et plus cher.",
    speed_label: "Vitesse",
    fast_mode_switch: "Mode rapide",
    fast_mode_note: "Des réponses plus rapides, à un prix plus élevé.",
    priority_inference_switch: "Priorité",
    priority_inference_note: "Des réponses plus rapides, à un prix plus élevé. Il faut un projet payant de niveau 2 \
                              ou 3.",
    transcription_model_label: "Transcription",
    speech_model_label: "Synthèse vocale",
    voice_label: "Voix",
    default_voice_template: "{voice} (par défaut)",
    listen: "Écouter",
    reading: "Lecture…",
    voice_sample_sentence: "Bonjour, je suis Cyrano\u{a0}: je vous montre, étape par étape, ce qu’il faut faire.",
};
