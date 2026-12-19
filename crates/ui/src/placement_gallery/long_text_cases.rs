use cyrano_ai_support_session::{
    CautionLevel, Indication, Language, Phase, PixelRect, Request, State, SuggestedAction, Voice,
};
use eframe::egui::{Vec2, vec2};

use crate::placement_gallery::GalleryCase;

/// A 13-inch laptop's display, in points.
const LAPTOP_SCREEN: Vec2 = vec2(1440.0, 900.0);
/// A small laptop's display, scaled up: short for the panel.
const SHORT_SCREEN: Vec2 = vec2(1280.0, 640.0);
/// A confirmation page's small print, in the middle of a browser's window.
const SMALL_PRINT: PixelRect = PixelRect { x: 120.0, y: 300.0, width: 620.0, height: 80.0 };
/// An email that runs down the left of the screen, with room beside it.
const TALL_EMAIL: PixelRect = PixelRect { x: 40.0, y: 60.0, width: 560.0, height: 780.0 };
/// What the pharmacy's small print means, as the canvas's long answer says
/// it: about thirteen lines of the panel's detail.
const PICKUP_DETAIL: &str = "Alle 19:30 al più tardi, presentando la tessera sanitaria della persona a cui è \
    intestata la ricetta. Se ci va qualcun altro al posto tuo, deve portare una delega firmata da te e una copia \
    del tuo documento d'identità. Se non ritiri entro quella data, la prenotazione si annulla da sola, ma la \
    ricetta resta valida: puoi prenotare di nuovo dal sito, o chiedere direttamente in farmacia.";
/// Twice as long: more than the tallest panel holds.
const LONG_PICKUP_DETAIL: &str = "Alle 19:30 al più tardi, presentando la tessera sanitaria della persona a cui \
    è intestata la ricetta. Se ci va qualcun altro al posto tuo, deve portare una delega firmata da te e una \
    copia del tuo documento d'identità. Il farmacista controlla la delega e il documento prima di consegnare i \
    farmaci, quindi tienili a portata di mano. Se non ritiri entro quella data, la prenotazione si annulla da \
    sola e i farmaci tornano disponibili per gli altri clienti. La ricetta però resta valida fino alla sua \
    scadenza: puoi prenotare di nuovo dal sito della farmacia, con lo stesso codice della ricetta, oppure \
    chiedere direttamente al banco. Se la ricetta è scaduta, devi chiederne una nuova al tuo medico, anche per \
    telefono o per email se lo studio lo permette.";

/// The cases of long indications: one that grows to the tallest panel, ones
/// that page, on a laptop's screen and on a short one, and a likely scam
/// with two suggested actions beside a tall area.
pub(crate) fn long_text_cases() -> Vec<GalleryCase> {
    vec![
        GalleryCase {
            name: "indication-grows-to-tallest",
            description: "An indication whose detail nearly fills the tallest panel the screen allows, unpaged",
            screen_size: LAPTOP_SCREEN,
            state: indication("Ritira entro il 14 dicembre", PICKUP_DETAIL, SMALL_PRINT, None, Vec::new()),
            language: Language::Italian,
        },
        GalleryCase {
            name: "indication-pages",
            description: "An indication whose detail is longer than the tallest panel: its first page, «1 di N» and \
                          Continua",
            screen_size: LAPTOP_SCREEN,
            state: indication("Ritira entro il 14 dicembre", LONG_PICKUP_DETAIL, SMALL_PRINT, None, Vec::new()),
            language: Language::Italian,
        },
        GalleryCase {
            name: "short-screen-indication-pages",
            description: "The long indication on a short screen, 1280 by 640, where its pages are shorter",
            screen_size: SHORT_SCREEN,
            state: indication("Ritira entro il 14 dicembre", LONG_PICKUP_DETAIL, SMALL_PRINT, None, Vec::new()),
            language: Language::Italian,
        },
        GalleryCase {
            name: "tall-area-scam-pages-two-actions",
            description: "A likely scam about a tall email with room beside it: a long detail that pages and two \
                          suggested actions",
            screen_size: LAPTOP_SCREEN,
            state: State {
                phase: Phase::Indication {
                    indication: Indication {
                        text: "È quasi certamente una truffa".to_string(),
                        detail: Some(LONG_PICKUP_DETAIL.to_string()),
                        target: TALL_EMAIL,
                        caution_level: Some(CautionLevel::Scam),
                        suggested_actions: vec![
                            suggested_action("Mostrami come eliminarla", "Voglio eliminare questa email"),
                            suggested_action("E se ho già pagato?", "Cosa faccio se ho già pagato?"),
                        ],
                    },
                },
                voice: Voice::Silent,
                update_waiting: false,
            },
            language: Language::Italian,
        },
        GalleryCase {
            name: "tall-area-multi-line",
            description: "An indication of several lines about a tall email with room beside it",
            screen_size: LAPTOP_SCREEN,
            state: indication(
                "Questa email chiede di pagare una fattura scaduta",
                "Viene da un indirizzo che non conosci e chiede di pagare entro oggi con un collegamento. Prima di \
                 farlo, controlla sul sito del fornitore.",
                TALL_EMAIL,
                Some(CautionLevel::Danger),
                Vec::new(),
            ),
            language: Language::Italian,
        },
    ]
}

fn indication(
    text: &str,
    detail: &str,
    target: PixelRect,
    caution_level: Option<CautionLevel>,
    suggested_actions: Vec<SuggestedAction>,
) -> State {
    let indication = Indication {
        text: text.to_string(),
        detail: Some(detail.to_string()),
        target,
        caution_level,
        suggested_actions,
    };
    State { phase: Phase::Indication { indication }, voice: Voice::Silent, update_waiting: false }
}

fn suggested_action(label: &str, request: &str) -> SuggestedAction {
    // The requests above are not blank.
    SuggestedAction {
        label: label.to_string(),
        request: Request::parse(request).expect("a request that is not blank"),
        first_step: None,
    }
}
