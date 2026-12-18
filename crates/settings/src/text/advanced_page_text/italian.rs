use super::AdvancedPageText;

pub(crate) const ITALIAN: AdvancedPageText = AdvancedPageText {
    title: "Avanzate",
    additional_instructions_label: "Istruzioni aggiuntive",
    additional_instructions_note: "Cyrano legge queste istruzioni a ogni richiesta. Scrivi, per esempio, quale \
                                   stampante hai, quali programmi usi, o come vuoi che ti guidi.",
    additional_instructions_load_problem: "Non riesco a leggere le istruzioni aggiuntive, quindi qui non puoi \
                                           modificarle.",
    additional_instructions_location_problem: "Non riesco a leggere le impostazioni, quindi non so dove sono le \
                                               istruzioni aggiuntive e qui non puoi modificarle.",
    guidance_instructions_label: "Istruzioni",
    guidance_instructions_note: "Ciò che il modello riceve a ogni richiesta. Le parole tra graffe sono completate all'inizio di ogni conversazione.",
    guidance_instructions_load_problem: "Non riesco a leggere le istruzioni, quindi qui non puoi modificarle.",
    restore_default: "Ripristina l'originale",
};
