use super::{HelpersPageText, month_name};
use crate::helpers::key_received_date::KeyReceivedDate;

pub(crate) const PORTUGUESE: HelpersPageText = HelpersPageText {
    title: "Ajuda à distância",
    introduction: "Um ajudante é alguém em quem confia. Numa sessão de ajuda à distância, vê o seu ecrã, fala \
                   consigo e mostra-lhe onde clicar.",
    your_profile: "Como aparece aos seus ajudantes",
    your_name_hint: "Como se chama?",
    name_needed: "Primeiro escreva o seu nome e guarde-o: os seus ajudantes vão vê-lo.",
    your_profile_save_failed: "Não é possível guardar o seu nome.",
    your_helpers: "Os seus ajudantes",
    add_helper: "Adicionar ajudante",
    name_hint: "Como se chama a pessoa?",
    choose_photo: "Escolher uma fotografia",
    change_photo: "Mudar a fotografia",
    pictures: "Imagens",
    generate_pairing_code: "Gerar código",
    save: "Guardar",
    cancel: "Cancelar",
    close: "Fechar",
    no_key_yet: "Ainda não tem a chave",
    waiting: "À espera",
    pairing_instruction_template: "{name} abre {address} e escreve este código. \
                                   É válido durante 10 minutos e só funciona uma vez. \
                                   Dê-o só a alguém que conheça e em quem confie, nunca a quem lhe telefonou.",
    key_received: "Recebeu a chave",
    edit_template: "Editar {name}",
    remove_template: "Remover {name}",
    photo_unreadable: "Esta imagem não pode ser usada. Escolha outra.",
    save_failed: "Não é possível guardar o ajudante.",
    pairing_failed: "Não consigo gerar o código. Tente de novo daqui a pouco.",
    pairing_expired: "O código já não é válido. Gere um novo.",
    wrong_pairing_code: "O código escrito não correspondia, ou a ligação foi interrompida. Gere um novo.",
    remove_failed: "Não é possível remover o ajudante.",
    load_problem: "Não é possível ler a lista de ajudantes.",
    key_since: portuguese_key_since,
};

/// In lower case, as European Portuguese writes them since the 1990 spelling
/// agreement.
const PORTUGUESE_MONTHS: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

/// "Tem a chave desde 8 de dezembro de 2025": "de" joins the day to the month,
/// and the month to the year. The 1st is a plain "1", as in Portugal, not the
/// "1.º" that Brazil writes.
fn portuguese_key_since(key_received_date: KeyReceivedDate, show_year: bool) -> String {
    let month = month_name(&PORTUGUESE_MONTHS, key_received_date);
    let year = if show_year { format!(" de {}", key_received_date.year) } else { String::new() };
    format!("Tem a chave desde {} de {month}{year}", key_received_date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portuguese_joins_the_month_to_the_year_with_de_when_the_year_shows() {
        // Exercise
        let key_since = portuguese_key_since(KeyReceivedDate { year: 2025, month: 12, day: 8 }, true);

        // Verify
        assert_eq!(key_since, "Tem a chave desde 8 de dezembro de 2025");
    }

    #[test]
    fn portuguese_writes_the_first_of_the_month_as_a_plain_number() {
        // Exercise
        let key_since = portuguese_key_since(KeyReceivedDate { year: 2025, month: 3, day: 1 }, false);

        // Verify
        assert_eq!(key_since, "Tem a chave desde 1 de março");
    }
}
