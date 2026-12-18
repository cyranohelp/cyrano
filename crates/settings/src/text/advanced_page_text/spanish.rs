use super::AdvancedPageText;

pub(crate) const SPANISH: AdvancedPageText = AdvancedPageText {
    title: "Avanzado",
    additional_instructions_label: "Instrucciones adicionales",
    additional_instructions_note: "Cyrano lee estas instrucciones con cada petición. Escribe, por ejemplo, qué \
                                   impresora tienes, qué programas usas o cómo quieres que te guíe.",
    additional_instructions_load_problem: "No se han podido leer las instrucciones adicionales, así que aquí no \
                                           puedes editarlas.",
    additional_instructions_location_problem: "No se han podido leer los ajustes, así que no se sabe dónde están \
                                               las instrucciones adicionales y aquí no puedes editarlas.",
    guidance_instructions_label: "Instrucciones",
    guidance_instructions_note: "Lo que recibe el modelo con cada petición. Las palabras entre llaves se rellenan al principio de cada conversación.",
    guidance_instructions_load_problem: "No se han podido leer las instrucciones, así que aquí no puedes editarlas.",
    restore_default: "Restaurar las originales",
};
