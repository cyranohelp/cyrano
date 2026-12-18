use super::ProviderOptionsText;

pub(crate) const ENGLISH: ProviderOptionsText = ProviderOptionsText {
    heading: "Advanced options",
    guidance_model_label: "Model",
    reasoning_level_label: "Reasoning",
    reasoning_level_minimal: "Minimal",
    reasoning_level_low: "Low",
    reasoning_level_medium: "Medium",
    reasoning_level_high: "High",
    reasoning_level_note: "Higher: more accurate, but slower and more expensive.",
    speed_label: "Speed",
    fast_mode_switch: "Fast mode",
    fast_mode_note: "Faster answers, at a higher price.",
    priority_inference_switch: "Priority",
    priority_inference_note: "Faster answers, at a higher price. Needs a tier 2 or 3 paid project.",
    transcription_model_label: "Transcription",
    speech_model_label: "Speech",
    voice_label: "Voice",
    default_voice_template: "{voice} (default)",
    listen: "Listen",
    reading: "Reading…",
    voice_sample_sentence: "Hello, I am Cyrano: I show you what to do, step by step.",
};
