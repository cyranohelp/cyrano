use super::ProviderOptionsText;

pub(crate) const GERMAN: ProviderOptionsText = ProviderOptionsText {
    heading: "Erweiterte Optionen",
    guidance_model_label: "Modell",
    reasoning_level_label: "Denkaufwand",
    reasoning_level_minimal: "Minimal",
    reasoning_level_low: "Niedrig",
    reasoning_level_medium: "Mittel",
    reasoning_level_high: "Hoch",
    reasoning_level_note: "Höher: genauer, aber langsamer und teurer.",
    speed_label: "Tempo",
    fast_mode_switch: "Schneller Modus",
    fast_mode_note: "Schnellere Antworten zu einem höheren Preis.",
    priority_inference_switch: "Priorität",
    priority_inference_note: "Schnellere Antworten zu einem höheren Preis. Dafür ist ein kostenpflichtiges \
                              Projekt der Stufe 2 oder 3 nötig.",
    transcription_model_label: "Transkription",
    speech_model_label: "Sprachausgabe",
    voice_label: "Stimme",
    default_voice_template: "{voice} (Standard)",
    listen: "Anhören",
    reading: "Ich lese vor…",
    voice_sample_sentence: "Hallo, ich bin Cyrano: Ich zeige Ihnen Schritt für Schritt, was zu tun ist.",
};
