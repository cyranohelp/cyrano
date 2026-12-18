use super::ProviderOptionsText;

pub(crate) const SPANISH: ProviderOptionsText = ProviderOptionsText {
    heading: "Opciones avanzadas",
    guidance_model_label: "Modelo",
    reasoning_level_label: "Razonamiento",
    reasoning_level_minimal: "Mínimo",
    reasoning_level_low: "Bajo",
    reasoning_level_medium: "Medio",
    reasoning_level_high: "Alto",
    reasoning_level_note: "Más alto: más preciso, pero más lento y más caro.",
    speed_label: "Velocidad",
    fast_mode_switch: "Modo rápido",
    fast_mode_note: "Respuestas más rápidas, a un precio más alto.",
    priority_inference_switch: "Prioridad",
    priority_inference_note: "Respuestas más rápidas, a un precio más alto. Requiere un proyecto de pago de nivel 2 \
                              o 3.",
    transcription_model_label: "Transcripción",
    speech_model_label: "Síntesis de voz",
    voice_label: "Voz",
    default_voice_template: "{voice} (predeterminada)",
    listen: "Escuchar",
    reading: "Estoy leyendo…",
    voice_sample_sentence: "Hola, soy Cyrano: te muestro paso a paso qué hacer.",
};
