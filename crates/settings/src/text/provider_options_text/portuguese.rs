use super::ProviderOptionsText;

pub(crate) const PORTUGUESE: ProviderOptionsText = ProviderOptionsText {
    heading: "Opções avançadas",
    guidance_model_label: "Modelo",
    reasoning_level_label: "Raciocínio",
    reasoning_level_minimal: "Mínimo",
    reasoning_level_low: "Baixo",
    reasoning_level_medium: "Médio",
    reasoning_level_high: "Alto",
    reasoning_level_note: "Mais alto: mais preciso, mas mais lento e mais caro.",
    speed_label: "Velocidade",
    fast_mode_switch: "Modo rápido",
    fast_mode_note: "Respostas mais rápidas, a um preço mais alto.",
    priority_inference_switch: "Prioridade",
    priority_inference_note: "Respostas mais rápidas, a um preço mais alto. É preciso um projeto pago de nível 2 ou \
                              3.",
    transcription_model_label: "Transcrição",
    speech_model_label: "Síntese de voz",
    voice_label: "Voz",
    default_voice_template: "{voice} (predefinida)",
    listen: "Ouvir",
    reading: "A ler…",
    voice_sample_sentence: "Olá, sou o Cyrano: mostro-lhe passo a passo o que fazer.",
};
