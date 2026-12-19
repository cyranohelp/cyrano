use cyrano_ai_support_session::{ClickStep, Indication, Language, Phase, PixelRect, State, Voice};
use eframe::egui::{Vec2, vec2};

use crate::placement_gallery::GalleryCase;

/// A 13-inch laptop's display, in points.
const LAPTOP_SCREEN: Vec2 = vec2(1440.0, 900.0);
/// A small laptop's display, scaled up: short for the panel.
const SHORT_SCREEN: Vec2 = vec2(1280.0, 640.0);
/// An ultra-wide monitor.
const WIDE_SCREEN: Vec2 = vec2(2560.0, 1080.0);
/// A button's size, in points.
const BUTTON: Vec2 = vec2(160.0, 44.0);

/// The cases of where the target is and how large: an element in each
/// corner, at the middle of each edge and in the middle, a tiny one, areas
/// up to the whole screen and areas that the screen's edge cuts, and a short
/// and a wide screen, the short one also with a step that ends with the next
/// button.
pub(crate) fn target_cases() -> Vec<GalleryCase> {
    let (width, height) = (f64::from(LAPTOP_SCREEN.x), f64::from(LAPTOP_SCREEN.y));
    vec![
        button_case("element-top-left", "A button in the top-left corner", 16.0, 52.0),
        button_case("element-top-right", "A button in the top-right corner", width - 176.0, 52.0),
        button_case("element-bottom-left", "A button in the bottom-left corner", 16.0, height - 60.0),
        button_case("element-bottom-right", "A button in the bottom-right corner", width - 176.0, height - 60.0),
        button_case("element-top-edge", "A button at the middle of the top edge", 640.0, 0.0),
        button_case("element-bottom-edge", "A button at the middle of the bottom edge", 640.0, height - 44.0),
        button_case("element-left-edge", "A button at the middle of the left edge", 0.0, 428.0),
        button_case("element-right-edge", "A button at the middle of the right edge", width - 160.0, 428.0),
        button_case("element-centre", "A button in the middle of the screen", 640.0, 428.0),
        GalleryCase {
            name: "element-tiny",
            description: "A 16-point icon in the middle of the screen",
            screen_size: LAPTOP_SCREEN,
            state: click_step(PixelRect { x: 712.0, y: 442.0, width: 16.0, height: 16.0 }, false),
            language: Language::Italian,
        },
        area_case("area-huge", "An area that covers most of the screen", LAPTOP_SCREEN, (40.0, 60.0, 1360.0, 800.0)),
        area_case("area-whole-screen", "An area that is the whole screen", LAPTOP_SCREEN, (0.0, 0.0, width, height)),
        area_case(
            "area-to-bottom-edge",
            "A large area that the bottom edge cuts, like a long email in a browser",
            LAPTOP_SCREEN,
            (330.0, 180.0, 1070.0, 720.0),
        ),
        area_case(
            "area-to-right-edge",
            "An area that the right edge cuts, in the middle of the screen's height",
            LAPTOP_SCREEN,
            (900.0, 220.0, 540.0, 420.0),
        ),
        area_case(
            "area-to-top-edge",
            "A wide area along the top edge, like a banner",
            LAPTOP_SCREEN,
            (200.0, 0.0, 1040.0, 260.0),
        ),
        area_case(
            "area-left-half",
            "An area that fills the left half of the screen, like a list of emails",
            LAPTOP_SCREEN,
            (0.0, 44.0, 720.0, 856.0),
        ),
        GalleryCase {
            name: "short-screen-element",
            description: "A button in the middle of a short screen, 1280 by 640",
            screen_size: SHORT_SCREEN,
            state: click_step(
                PixelRect { x: 560.0, y: 298.0, width: f64::from(BUTTON.x), height: f64::from(BUTTON.y) },
                false,
            ),
            language: Language::Italian,
        },
        GalleryCase {
            name: "short-screen-element-next-button",
            description: "A button in the middle of a short screen, 1280 by 640, at a click step that ends with \
                          Avanti, where clicks cannot be seen: its panel is taller",
            screen_size: SHORT_SCREEN,
            state: click_step(
                PixelRect { x: 560.0, y: 298.0, width: f64::from(BUTTON.x), height: f64::from(BUTTON.y) },
                true,
            ),
            language: Language::Italian,
        },
        area_case(
            "short-screen-area",
            "An area of the middle half of a short screen, 1280 by 640",
            SHORT_SCREEN,
            (320.0, 160.0, 640.0, 320.0),
        ),
        GalleryCase {
            name: "wide-screen-element",
            description: "A button near the right edge of an ultra-wide screen, 2560 by 1080",
            screen_size: WIDE_SCREEN,
            state: click_step(
                PixelRect { x: 2300.0, y: 120.0, width: f64::from(BUTTON.x), height: f64::from(BUTTON.y) },
                false,
            ),
            language: Language::Italian,
        },
        area_case(
            "wide-screen-area",
            "An area in the middle of an ultra-wide screen, 2560 by 1080",
            WIDE_SCREEN,
            (760.0, 140.0, 1040.0, 800.0),
        ),
    ]
}

fn button_case(name: &'static str, description: &'static str, x: f64, y: f64) -> GalleryCase {
    GalleryCase {
        name,
        description,
        screen_size: LAPTOP_SCREEN,
        state: click_step(PixelRect { x, y, width: f64::from(BUTTON.x), height: f64::from(BUTTON.y) }, false),
        language: Language::Italian,
    }
}

/// An indication about the area of `x`, `y`, `width` and `height` pixels.
fn area_case(
    name: &'static str,
    description: &'static str,
    screen_size: Vec2,
    (x, y, width, height): (f64, f64, f64, f64),
) -> GalleryCase {
    let indication = Indication {
        text: "È un avviso della banca".to_string(),
        detail: Some("Dice che il pagamento di ieri è andato a buon fine.".to_string()),
        target: PixelRect { x, y, width, height },
        caution_level: None,
        suggested_actions: Vec::new(),
    };
    GalleryCase {
        name,
        description,
        screen_size,
        state: State { phase: Phase::Indication { indication }, voice: Voice::Silent, update_waiting: false },
        language: Language::Italian,
    }
}

/// The first step, without a caution, to click `target`; it ends with the
/// next button if `ends_with_next_button`.
fn click_step(target: PixelRect, ends_with_next_button: bool) -> State {
    let step = ClickStep {
        instruction: "Clicca su «Salva»".to_string(),
        detail: None,
        target,
        recovery: false,
        completes_request: false,
        caution_level: None,
    };
    State {
        phase: Phase::ClickStep { number: 1, step, ends_with_next_button },
        voice: Voice::Silent,
        update_waiting: false,
    }
}
