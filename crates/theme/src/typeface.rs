use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontId};

/// The canvas's typeface, Atkinson Hyperlegible, made for readers with low
/// vision. It is under the SIL Open Font License, in `assets/fonts`.
const REGULAR_TTF: &[u8] = include_bytes!("../../../assets/fonts/AtkinsonHyperlegible-Regular.ttf");
const BOLD_TTF: &[u8] = include_bytes!("../../../assets/fonts/AtkinsonHyperlegible-Bold.ttf");
const REGULAR: &str = "Atkinson Hyperlegible";
const BOLD: &str = "Atkinson Hyperlegible Bold";

/// The canvas's typeface, in its two weights, which the desktop app's windows and
/// the settings window write in.
pub struct Typeface;

impl Typeface {
    /// Makes Atkinson Hyperlegible the proportional font of `context`, and its
    /// bold the bold family. egui's own fonts stay behind them for any
    /// character they lack.
    pub fn install(context: &Context) {
        let mut font_definitions = FontDefinitions::default();
        font_definitions.font_data.insert(REGULAR.to_string(), Arc::new(FontData::from_static(REGULAR_TTF)));
        font_definitions.font_data.insert(BOLD.to_string(), Arc::new(FontData::from_static(BOLD_TTF)));
        let fallbacks = font_definitions.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
        font_definitions.families.entry(FontFamily::Proportional).or_default().insert(0, REGULAR.to_string());
        let bold_family = std::iter::once(BOLD.to_string()).chain(fallbacks).collect();
        font_definitions.families.insert(FontFamily::Name(BOLD.into()), bold_family);
        context.set_fonts(font_definitions);
    }

    pub fn regular(size: f32) -> FontId {
        FontId::proportional(size)
    }

    pub fn bold(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(BOLD.into()))
    }

    /// The height of a line of text of `size`: 1.15 times it for the titles
    /// of 30 and 36, 1.35 times for all text from 14 to 24.
    pub fn line_height(size: f32) -> f32 {
        let line_height_ratio = if size >= TITLE_SIZE { 1.15 } else { 1.35 };
        (size * line_height_ratio).round()
    }
}

/// The smallest of the titles' sizes, whose lines are tighter.
const TITLE_SIZE: f32 = 30.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bold_family_writes_text_in_the_bold_font() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);

        // Exercise
        let mut bold_width = 0.0;
        let mut regular_width = 0.0;
        context
            .run_ui(Default::default(), |ui| {
                let painter = ui.painter();
                bold_width =
                    painter.layout_no_wrap("Fatto!".to_string(), Typeface::bold(30.0), Default::default()).size().x;
                regular_width =
                    painter.layout_no_wrap("Fatto!".to_string(), Typeface::regular(30.0), Default::default()).size().x;
            })
            .drop_without_applying_deltas();

        // Verify
        assert!(bold_width > regular_width);
    }
}
