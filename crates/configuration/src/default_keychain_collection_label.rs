use crate::Language;

/// The name of the default collection that the desktop app creates in the
/// Secret Service when there is none, in `language`: libsecret's own, as
/// GNOME translates it, which the keyring's prompt and the system's
/// passwords application show.
pub(crate) fn default_keychain_collection_label(language: Language) -> &'static str {
    match language {
        Language::Italian => "Portachiavi predefinito",
        Language::English => "Default keyring",
        Language::Lithuanian => "Numatytoji raktinė",
        Language::Spanish => "Depósito de claves predeterminado",
        Language::French => "Trousseau de clés par défaut",
        Language::German => "Standard-Schlüsselbund",
        Language::Portuguese => "Chaveiro predefinido",
        Language::Polish => "Domyślna baza kluczy",
    }
}
