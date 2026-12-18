use super::ProviderOptionsText;

pub(crate) const POLISH: ProviderOptionsText = ProviderOptionsText {
    heading: "Opcje zaawansowane",
    guidance_model_label: "Model",
    reasoning_level_label: "Rozumowanie",
    reasoning_level_minimal: "Minimalne",
    reasoning_level_low: "Niskie",
    reasoning_level_medium: "Średnie",
    reasoning_level_high: "Wysokie",
    reasoning_level_note: "Wyższe: dokładniej, ale wolniej i drożej.",
    speed_label: "Szybkość",
    fast_mode_switch: "Tryb szybki",
    fast_mode_note: "Szybsze odpowiedzi za wyższą cenę.",
    priority_inference_switch: "Priorytet",
    priority_inference_note: "Szybsze odpowiedzi za wyższą cenę. Wymaga płatnego projektu na poziomie 2 lub 3.",
    transcription_model_label: "Transkrypcja",
    speech_model_label: "Synteza mowy",
    voice_label: "Głos",
    default_voice_template: "{voice} (domyślny)",
    listen: "Posłuchaj",
    reading: "Czytam…",
    voice_sample_sentence: "Cześć, jestem Cyrano: pokażę ci krok po kroku, co zrobić.",
};
