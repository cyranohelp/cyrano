use cyrano_cloud_client::Language;

/// The AI support session's language, as the server takes it.
pub(crate) fn wire_language(language: cyrano_ai_support_session::Language) -> Language {
    match language {
        cyrano_ai_support_session::Language::Italian => Language::It,
        cyrano_ai_support_session::Language::English => Language::En,
        cyrano_ai_support_session::Language::Lithuanian => Language::Lt,
        cyrano_ai_support_session::Language::Spanish => Language::Es,
        cyrano_ai_support_session::Language::French => Language::Fr,
        cyrano_ai_support_session::Language::German => Language::De,
        cyrano_ai_support_session::Language::Portuguese => Language::Pt,
        cyrano_ai_support_session::Language::Polish => Language::Pl,
    }
}
