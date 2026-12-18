use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

// The support key is a "llave", as Spanish macOS calls passkeys "llaves de
// acceso"; a provider's key is a "clave", as Spanish software calls an API key.
pub(crate) const SPANISH: HelpersPageText = HelpersPageText {
    title: "Asistencia remota",
    introduction: "Un ayudante es alguien de confianza. En una sesión de asistencia remota, ve tu pantalla, habla \
                   contigo y te indica dónde hacer clic.",
    your_profile: "Cómo te ven tus ayudantes",
    your_name_hint: "¿Cómo te llamas?",
    name_needed: "Primero escribe tu nombre y guárdalo: tus ayudantes lo ven.",
    your_profile_save_failed: "No se ha podido guardar tu nombre.",
    your_helpers: "Tus ayudantes",
    add_helper: "Añadir un ayudante",
    name_hint: "¿Cómo se llama?",
    choose_photo: "Elegir una foto",
    change_photo: "Cambiar la foto",
    pictures: "Imágenes",
    generate_pairing_code: "Generar código",
    save: "Guardar",
    cancel: "Cancelar",
    close: "Cerrar",
    no_key_yet: "Aún no tiene la llave",
    waiting: "En espera",
    pairing_instruction_template: "{name} abre {address} y escribe este código. \
                                   Dura 10 minutos y solo sirve una vez. \
                                   Dáselo solo a alguien que conozcas y en quien confíes, nunca a quien te haya \
                                   llamado.",
    key_received: "Ha recibido la llave",
    edit_template: "Editar a {name}",
    remove_template: "Quitar a {name}",
    photo_unreadable: "Esta imagen no se puede usar. Elige otra.",
    save_failed: "No se ha podido guardar al ayudante.",
    pairing_failed: "No consigo generar el código. Vuelve a intentarlo dentro de un rato.",
    pairing_expired: "El código ya no es válido. Genera uno nuevo.",
    wrong_pairing_code: "El código escrito no coincidía o se ha interrumpido la conexión. Genera uno nuevo.",
    remove_failed: "No se ha podido quitar al ayudante.",
    load_problem: "No se ha podido cargar la lista de ayudantes.",
    key_since: spanish_key_since,
};

/// Lowercase, as Spanish writes them.
const SPANISH_MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// "Tiene la llave desde el 8 de diciembre de 2025": "de" joins the day, the
/// month and the year, and the 1st is written "1", as in Spain.
fn spanish_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let month = month_name(&SPANISH_MONTHS, key_received_date);
    let year = if show_year { format!(" de {}", key_received_date.year) } else { String::new() };
    format!("Tiene la llave desde el {} de {month}{year}", key_received_date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanish_joins_the_day_the_month_and_the_year_with_de() {
        // Exercise
        let key_since = spanish_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, true);

        // Verify
        assert_eq!(key_since, "Tiene la llave desde el 8 de diciembre de 2025");
    }

    #[test]
    fn spanish_writes_the_first_of_the_month_as_a_number() {
        // Exercise
        let key_since = spanish_key_since(KeyReceivedDate { year: 2025, month: 3, day: 1 }, false);

        // Verify
        assert_eq!(key_since, "Tiene la llave desde el 1 de marzo");
    }
}
