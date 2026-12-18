use cyrano_ai_support_session::Language;

/// The name of `language` in `clips/clips.json` and the report.
pub(crate) fn language_name(language: Language) -> &'static str {
    match language {
        Language::Italian => "italian",
        Language::English => "english",
        Language::Lithuanian => "lithuanian",
        Language::Spanish => "spanish",
        Language::French => "french",
        Language::German => "german",
        Language::Portuguese => "portuguese",
        Language::Polish => "polish",
    }
}
