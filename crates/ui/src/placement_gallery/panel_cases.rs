use cyrano_ai_support_session::{
    CautionLevel, ClickStep, Indication, Language, Phase, PixelRect, Request, State, SuggestedAction, Voice,
};
use eframe::egui::{Vec2, vec2};

use crate::placement_gallery::GalleryCase;

/// A 13-inch laptop's display, in points.
const LAPTOP_SCREEN: Vec2 = vec2(1440.0, 900.0);
/// A button left of the middle, with room for the panel on every side.
const BUTTON: PixelRect = PixelRect { x: 360.0, y: 380.0, width: 160.0, height: 44.0 };
/// An email in the middle of a browser's window.
const EMAIL: PixelRect = PixelRect { x: 330.0, y: 180.0, width: 760.0, height: 520.0 };

/// The cases of what the panel holds: each caution's level, texts at their
/// limits and beyond, and the mascot at rest.
pub(crate) fn panel_cases() -> Vec<GalleryCase> {
    vec![
        GalleryCase {
            name: "rest",
            description: "The mascot at rest, perched on the listening panel",
            screen_size: LAPTOP_SCREEN,
            state: State {
                phase: Phase::Listening {
                    levels: vec![0.02, 0.05, 0.09, 0.04, 0.07, 0.01, 0.06, 0.03],
                    transcript: String::new(),
                },
                voice: Voice::Silent,
                update_waiting: false,
            },
            language: Language::Italian,
        },
        GalleryCase {
            name: "step-confirm",
            description: "A step of the Confirm level, with its warning",
            screen_size: LAPTOP_SCREEN,
            state: click_step(ClickStep {
                instruction: "Clicca su «Svuota il cestino»".to_string(),
                detail: Some("Elimina per sempre tutto quello che c'è nel cestino.".to_string()),
                target: BUTTON,
                recovery: false,
                completes_request: true,
                caution_level: Some(CautionLevel::Confirm),
            }),
            language: Language::Italian,
        },
        GalleryCase {
            name: "step-danger",
            description: "A step of the Danger level, with its warning",
            screen_size: LAPTOP_SCREEN,
            state: click_step(ClickStep {
                instruction: "Clicca su «Consenti l'accesso»".to_string(),
                detail: Some("Attenzione: così qualcuno può entrare nel tuo computer.".to_string()),
                target: BUTTON,
                recovery: false,
                completes_request: false,
                caution_level: Some(CautionLevel::Danger),
            }),
            language: Language::Italian,
        },
        GalleryCase {
            name: "scam-area-to-right-edge-german",
            description: "An indication of the Scam level in German about an area that the right edge cuts",
            screen_size: LAPTOP_SCREEN,
            state: State {
                phase: Phase::Indication {
                    indication: Indication {
                        text: "Diese E-Mail ist fast sicher Betrug".to_string(),
                        detail: Some(
                            "Der Absender gibt sich als Ihr Anbieter aus und verlangt eine sofortige Zahlung."
                                .to_string(),
                        ),
                        target: PixelRect { x: 900.0, y: 220.0, width: 540.0, height: 420.0 },
                        caution_level: Some(CautionLevel::Scam),
                        suggested_actions: Vec::new(),
                    },
                },
                voice: Voice::Silent,
                update_waiting: false,
            },
            language: Language::German,
        },
        GalleryCase {
            name: "step-long-texts",
            description: "A step without a caution whose instruction and detail run long: its panel has no limit",
            screen_size: LAPTOP_SCREEN,
            state: click_step(ClickStep {
                instruction: "Clicca sul pulsante azzurro con scritto «Continua con la registrazione del \
                              nuovo account»"
                    .to_string(),
                detail: Some(
                    "Si trova sotto il modulo, dopo le caselle del nome, del cognome, dell'indirizzo email e \
                     della password, e prima del collegamento per chi ha già un account. Se non lo vedi, \
                     scorri la pagina verso il basso con la rotellina del mouse."
                        .to_string(),
                ),
                target: BUTTON,
                recovery: false,
                completes_request: false,
                caution_level: None,
            }),
            language: Language::Italian,
        },
        GalleryCase {
            name: "indication-plain",
            description: "An indication without a caution about a button",
            screen_size: LAPTOP_SCREEN,
            state: indication(Indication {
                text: "È questo qui".to_string(),
                detail: Some("Il pulsante per stampare è in alto, accanto a quello per salvare.".to_string()),
                target: BUTTON,
                caution_level: None,
                suggested_actions: Vec::new(),
            }),
            language: Language::Italian,
        },
        GalleryCase {
            name: "indication-texts-at-limits",
            description: "An indication whose title takes its two lines, with four lines of detail",
            screen_size: LAPTOP_SCREEN,
            state: indication(Indication {
                text: "Questa email chiede di pagare una fattura scaduta".to_string(),
                detail: Some(
                    "Viene da un indirizzo che non conosci e chiede di pagare entro oggi con un \
                     collegamento. Prima di farlo, controlla sul sito del fornitore."
                        .to_string(),
                ),
                target: EMAIL,
                caution_level: None,
                suggested_actions: Vec::new(),
            }),
            language: Language::Italian,
        },
        GalleryCase {
            name: "indication-texts-beyond-limits",
            description: "An indication of the Danger level whose title runs past its two lines, cut short, and whose long detail grows the panel",
            screen_size: LAPTOP_SCREEN,
            state: indication(Indication {
                text: "Questa email dice che il tuo dominio sarà sospeso entro ventiquattro ore se non paghi"
                    .to_string(),
                detail: Some(
                    "È stata inoltrata da un indirizzo che non è quello del tuo fornitore, e il collegamento \
                     porta a un sito con un nome diverso. Le truffe usano spesso la fretta e la paura di \
                     perdere qualcosa per farti pagare senza controllare. Non cliccare sul collegamento e \
                     non rispondere: se hai dubbi, entra nel sito del fornitore scrivendone tu l'indirizzo, \
                     oppure chiedi a qualcuno di fiducia."
                        .to_string(),
                ),
                target: EMAIL,
                caution_level: Some(CautionLevel::Danger),
                suggested_actions: Vec::new(),
            }),
            language: Language::Italian,
        },
        GalleryCase {
            name: "indication-danger",
            description: "An indication of the Danger level",
            screen_size: LAPTOP_SCREEN,
            state: State {
                phase: Phase::Indication {
                    indication: Indication {
                        text: "Questo programma controlla il computer da lontano".to_string(),
                        detail: Some("Chi lo usa vede e muove tutto: avvialo solo con chi conosci.".to_string()),
                        target: BUTTON,
                        caution_level: Some(CautionLevel::Danger),
                        suggested_actions: Vec::new(),
                    },
                },
                voice: Voice::Silent,
                update_waiting: false,
            },
            language: Language::Italian,
        },
        GalleryCase {
            name: "indication-scam-two-actions",
            description: "An indication of the Scam level about an email, with two suggested actions, while the \
                          voice reads it",
            screen_size: LAPTOP_SCREEN,
            state: State {
                phase: Phase::Indication {
                    indication: Indication {
                        text: "È quasi certamente una truffa".to_string(),
                        detail: Some(
                            "Il mittente finge di essere il tuo fornitore e chiede di pagare subito.".to_string(),
                        ),
                        target: EMAIL,
                        caution_level: Some(CautionLevel::Scam),
                        suggested_actions: vec![
                            suggested_action("Mostrami come eliminarla", "Voglio eliminare questa email"),
                            suggested_action("E se ho già pagato?", "Cosa faccio se ho già pagato?"),
                        ],
                    },
                },
                voice: Voice::Speaking,
                update_waiting: false,
            },
            language: Language::Italian,
        },
    ]
}

fn click_step(step: ClickStep) -> State {
    State {
        phase: Phase::ClickStep { number: 2, step, ends_with_next_button: false },
        voice: Voice::Silent,
        update_waiting: false,
    }
}

fn indication(indication: Indication) -> State {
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
