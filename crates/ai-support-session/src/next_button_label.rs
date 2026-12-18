use crate::Language;

/// The label of the next button, the panel's button that ends a manual step,
/// and a click step where the user's click cannot be seen, in `language`.
/// The user interface shows it in the desktop app's language, and the step's
/// spoken hint names it the same, whatever language the hint is spoken in, so
/// that the user hears the word he sees: the one definition of both.
pub const fn next_button_label(language: Language) -> &'static str {
    match language {
        Language::Italian => "Avanti",
        Language::English => "Next",
        Language::Lithuanian => "Toliau",
        Language::Spanish => "Siguiente",
        Language::French => "Suivant",
        Language::German => "Weiter",
        Language::Portuguese => "Seguinte",
        Language::Polish => "Dalej",
    }
}
