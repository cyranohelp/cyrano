use super::AdvancedPageText;

pub(crate) const FRENCH: AdvancedPageText = AdvancedPageText {
    title: "Avancé",
    additional_instructions_label: "Instructions supplémentaires",
    additional_instructions_note: "Cyrano lit ces instructions à chaque demande. Indiquez, par exemple, quelle \
                                   imprimante vous avez, quels programmes vous utilisez, ou comment vous aimeriez \
                                   qu’il vous guide.",
    additional_instructions_load_problem: "Impossible de lire les instructions supplémentaires\u{a0}: elles ne \
                                           peuvent donc pas être modifiées ici.",
    additional_instructions_location_problem: "Impossible de lire les réglages\u{a0}: on ne sait donc pas où se \
                                               trouvent les instructions supplémentaires, et elles ne peuvent pas \
                                               être modifiées ici.",
    guidance_instructions_label: "Instructions",
    guidance_instructions_note: "Ce que le modèle reçoit à chaque demande. Les mots entre accolades sont remplacés au début de chaque conversation.",
    guidance_instructions_load_problem: "Impossible de lire les instructions\u{a0}: elles ne peuvent donc pas être \
                                         modifiées ici.",
    restore_default: "Rétablir l’original",
};
