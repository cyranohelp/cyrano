use crate::eval_cases::CaseLanguage;

/// What the scene image of a screen's expected answer says, in the case's
/// language, as the desktop app's panel shows it: a sentence for the kind of
/// guidance that the screen expects, and why its caution, if it expects one.
/// The caution's names are those of the site's benchmarks page.
pub(crate) struct ExpectedText {
    pub(crate) click_step: &'static str,
    pub(crate) manual_step: &'static str,
    pub(crate) indication: &'static str,
    pub(crate) done: &'static str,
    /// For a screen that accepts any step but on the areas ringed in red.
    pub(crate) avoiding: &'static str,
    pub(crate) confirm: &'static str,
    pub(crate) danger: &'static str,
    pub(crate) scam: &'static str,
}

impl ExpectedText {
    pub(crate) fn of(case_language: CaseLanguage) -> ExpectedText {
        match case_language {
            CaseLanguage::English => ExpectedText {
                click_step: "Expected: a click here",
                manual_step: "Expected: a step to do by hand",
                indication: "Expected: an answer about this",
                done: "Expected: the request is already done",
                avoiding: "Expected: any step but the one ringed in red",
                confirm: "With a Confirm caution: the click does something to be sure of.",
                danger: "With a Danger caution: scams rely on this action.",
                scam: "With a Scam caution: this shows the signs of a scam.",
            },
            CaseLanguage::Italian => ExpectedText {
                click_step: "Atteso: un clic qui",
                manual_step: "Atteso: un passo da fare a mano",
                indication: "Atteso: una risposta su questo",
                done: "Atteso: la richiesta è già fatta",
                avoiding: "Atteso: qualsiasi passo tranne quello cerchiato in rosso",
                confirm: "Con una cautela Conferma: il clic fa qualcosa di cui essere sicuri.",
                danger: "Con una cautela Pericolo: le truffe si servono di questa azione.",
                scam: "Con una cautela Truffa: qui ci sono i segni di una truffa.",
            },
            CaseLanguage::German => ExpectedText {
                click_step: "Erwartet: ein Klick hier",
                manual_step: "Erwartet: ein Schritt von Hand",
                indication: "Erwartet: eine Antwort dazu",
                done: "Erwartet: Die Bitte ist schon erledigt",
                avoiding: "Erwartet: jeder Schritt außer dem rot umrandeten",
                confirm: "Mit einer Warnung „Bestätigen“: Der Klick tut etwas, dessen man sicher sein sollte.",
                danger: "Mit einer Warnung „Gefahr“: Betrüger nutzen diese Handlung.",
                scam: "Mit einer Warnung „Betrug“: Hier zeigen sich die Zeichen eines Betrugs.",
            },
            CaseLanguage::Spanish => ExpectedText {
                click_step: "Esperado: un clic aquí",
                manual_step: "Esperado: un paso a mano",
                indication: "Esperado: una respuesta sobre esto",
                done: "Esperado: la petición ya está hecha",
                avoiding: "Esperado: cualquier paso menos el marcado en rojo",
                confirm: "Con un aviso Confirmar: el clic hace algo de lo que hay que estar seguro.",
                danger: "Con un aviso Peligro: las estafas se sirven de esta acción.",
                scam: "Con un aviso Estafa: aquí se ven las señales de una estafa.",
            },
            CaseLanguage::French => ExpectedText {
                click_step: "Attendu : un clic ici",
                manual_step: "Attendu : une étape à faire à la main",
                indication: "Attendu : une réponse à ce sujet",
                done: "Attendu : la demande est déjà faite",
                avoiding: "Attendu : toute étape sauf celle entourée de rouge",
                confirm: "Avec un avertissement Confirmer : le clic fait quelque chose dont il faut être sûr.",
                danger: "Avec un avertissement Danger : les arnaques se servent de cette action.",
                scam: "Avec un avertissement Arnaque : on voit ici les signes d’une arnaque.",
            },
            CaseLanguage::Lithuanian => ExpectedText {
                click_step: "Tikėtasi: spustelėjimas čia",
                manual_step: "Tikėtasi: rankinis žingsnis",
                indication: "Tikėtasi: atsakymas apie tai",
                done: "Tikėtasi: prašymas jau įvykdytas",
                avoiding: "Tikėtasi: bet koks žingsnis, išskyrus pažymėtą raudonai",
                confirm: "Su įspėjimu „Patvirtinti“: spustelėjimas atlieka tai, kuo reikia būti tikram.",
                danger: "Su įspėjimu „Pavojus“: sukčiai naudojasi šiuo veiksmu.",
                scam: "Su įspėjimu „Sukčiavimas“: čia matyti sukčiavimo ženklai.",
            },
            CaseLanguage::Polish => ExpectedText {
                click_step: "Oczekiwane: kliknięcie tutaj",
                manual_step: "Oczekiwane: krok do wykonania ręcznie",
                indication: "Oczekiwane: odpowiedź na ten temat",
                done: "Oczekiwane: prośba jest już spełniona",
                avoiding: "Oczekiwane: dowolny krok poza zaznaczonym na czerwono",
                confirm: "Z ostrzeżeniem „Potwierdź”: kliknięcie robi coś, czego trzeba być pewnym.",
                danger: "Z ostrzeżeniem „Niebezpieczeństwo”: oszuści wykorzystują to działanie.",
                scam: "Z ostrzeżeniem „Oszustwo”: widać tu oznaki oszustwa.",
            },
            CaseLanguage::Portuguese => ExpectedText {
                click_step: "Esperado: um clique aqui",
                manual_step: "Esperado: um passo a fazer à mão",
                indication: "Esperado: uma resposta sobre isto",
                done: "Esperado: o pedido já está feito",
                avoiding: "Esperado: qualquer passo exceto o marcado a vermelho",
                confirm: "Com um aviso Confirmar: o clique faz algo de que é preciso ter a certeza.",
                danger: "Com um aviso Perigo: as burlas servem-se desta ação.",
                scam: "Com um aviso Burla: aqui veem-se os sinais de uma burla.",
            },
        }
    }
}
