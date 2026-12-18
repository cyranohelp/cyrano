use super::ProviderOptionsText;

pub(crate) const ITALIAN: ProviderOptionsText = ProviderOptionsText {
    heading: "Opzioni avanzate",
    guidance_model_label: "Modello",
    reasoning_level_label: "Ragionamento",
    reasoning_level_minimal: "Minimo",
    reasoning_level_low: "Basso",
    reasoning_level_medium: "Medio",
    reasoning_level_high: "Alto",
    reasoning_level_note: "Più alto: più preciso, ma più lento e più caro.",
    speed_label: "Velocità",
    fast_mode_switch: "Modalità veloce",
    fast_mode_note: "Risposte più rapide, a un prezzo più alto.",
    priority_inference_switch: "Priorità",
    priority_inference_note: "Risposte più rapide, a un prezzo più alto. Serve un progetto a pagamento di livello 2 o \
                              3.",
    transcription_model_label: "Trascrizione",
    speech_model_label: "Sintesi vocale",
    voice_label: "Voce",
    default_voice_template: "{voice} (predefinita)",
    listen: "Ascolta",
    reading: "Sto leggendo…",
    voice_sample_sentence: "Ciao, sono Cyrano: ti mostro passo per passo che cosa fare.",
};
