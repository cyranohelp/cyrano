use super::AdvancedPageText;

pub(crate) const GERMAN: AdvancedPageText = AdvancedPageText {
    title: "Erweitert",
    additional_instructions_label: "Zusätzliche Anweisungen",
    additional_instructions_note: "Cyrano liest diese Anweisungen bei jeder Anfrage. Schreiben Sie zum Beispiel, \
                                   welchen Drucker Sie haben, welche Programme Sie nutzen oder wie Cyrano Sie anleiten \
                                   soll.",
    additional_instructions_load_problem: "Die zusätzlichen Anweisungen konnten nicht gelesen werden, deshalb \
                                           lassen sie sich hier nicht bearbeiten.",
    additional_instructions_location_problem: "Die Einstellungen konnten nicht gelesen werden. Deshalb ist unklar, \
                                               wo die zusätzlichen Anweisungen liegen, und sie lassen sich hier \
                                               nicht bearbeiten.",
    guidance_instructions_label: "Anweisungen",
    guidance_instructions_note: "Was das Modell bei jeder Anfrage erhält. Wörter in geschweiften Klammern werden zu Beginn jedes Gesprächs ersetzt.",
    guidance_instructions_load_problem: "Die Anweisungen konnten nicht gelesen werden, deshalb lassen sie sich hier \
                                         nicht bearbeiten.",
    restore_default: "Original wiederherstellen",
};
