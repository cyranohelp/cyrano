//! The configured language, in the types of the crates that take it.

/// The desktop app's own language, which `AiSupportSession` shows and speaks.
pub(crate) fn ai_support_session_language(
    language: cyrano_configuration::Language,
) -> cyrano_ai_support_session::Language {
    match language {
        cyrano_configuration::Language::Italian => cyrano_ai_support_session::Language::Italian,
        cyrano_configuration::Language::English => cyrano_ai_support_session::Language::English,
        cyrano_configuration::Language::Lithuanian => cyrano_ai_support_session::Language::Lithuanian,
        cyrano_configuration::Language::Spanish => cyrano_ai_support_session::Language::Spanish,
        cyrano_configuration::Language::French => cyrano_ai_support_session::Language::French,
        cyrano_configuration::Language::German => cyrano_ai_support_session::Language::German,
        cyrano_configuration::Language::Portuguese => cyrano_ai_support_session::Language::Portuguese,
        cyrano_configuration::Language::Polish => cyrano_ai_support_session::Language::Polish,
    }
}

/// The language the server is asked to write, hear and speak.
pub(crate) fn cloud_language(language: cyrano_configuration::Language) -> cyrano_cloud_client::Language {
    match language {
        cyrano_configuration::Language::Italian => cyrano_cloud_client::Language::It,
        cyrano_configuration::Language::English => cyrano_cloud_client::Language::En,
        cyrano_configuration::Language::Lithuanian => cyrano_cloud_client::Language::Lt,
        cyrano_configuration::Language::Spanish => cyrano_cloud_client::Language::Es,
        cyrano_configuration::Language::French => cyrano_cloud_client::Language::Fr,
        cyrano_configuration::Language::German => cyrano_cloud_client::Language::De,
        cyrano_configuration::Language::Portuguese => cyrano_cloud_client::Language::Pt,
        cyrano_configuration::Language::Polish => cyrano_cloud_client::Language::Pl,
    }
}
