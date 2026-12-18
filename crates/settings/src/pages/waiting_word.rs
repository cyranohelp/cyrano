use std::sync::Arc;
use std::time::Duration;

use cyrano_theme::{Typeface, YELLOW};
use eframe::egui::{Color32, Galley, Sense, Ui};

use crate::settings_theme::BODY_SIZE;

/// The pale band of the sweep that crosses the word.
const GLOW: Color32 = Color32::from_rgb(0xFF, 0xF6, 0xCC);
/// The band's width, as a share of the word's.
const BAND_WIDTH: f32 = 1.0 / 3.0;
/// In seconds: the band crosses the word from left to right, then the word
/// rests plain, and again.
const CROSSING_TIME: f64 = 1.4;
const RESTING_TIME: f64 = 0.8;

/// Where the sweep is in its cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SweepPhase {
    /// The band's centre, as a share of the word's width from its left: from
    /// before the word to past it, so that the band enters and leaves whole.
    Crossing { band_centre: f32 },
    /// The word is plain until the next crossing, in `remaining`.
    Resting { remaining: Duration },
}

/// `text`, in the row status's bold yellow, with the sweep that says the
/// row waits: a pale band that crosses its letters, and again. It asks for
/// the frames that the sweep needs, and only those.
pub(crate) fn waiting_word(ui: &mut Ui, text: &str) {
    let sweep_phase = sweep_phase(ui.input(|input| input.time));
    let galley = ui.painter().layout_no_wrap(text.to_string(), Typeface::bold(BODY_SIZE), YELLOW);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    let galley = match sweep_phase {
        SweepPhase::Crossing { band_centre } => {
            ui.ctx().request_repaint();
            swept(galley, band_centre)
        }
        SweepPhase::Resting { remaining } => {
            ui.ctx().request_repaint_after(remaining);
            galley
        }
    };
    ui.painter().galley(rect.min, galley, YELLOW);
}

/// The sweep's phase at `time`, in seconds.
fn sweep_phase(time: f64) -> SweepPhase {
    let time_in_cycle = time.rem_euclid(CROSSING_TIME + RESTING_TIME);
    if time_in_cycle < CROSSING_TIME {
        let progress = (time_in_cycle / CROSSING_TIME) as f32;
        let band_centre = -BAND_WIDTH / 2.0 + (1.0 + BAND_WIDTH) * progress;
        SweepPhase::Crossing { band_centre }
    } else {
        SweepPhase::Resting { remaining: Duration::from_secs_f64(CROSSING_TIME + RESTING_TIME - time_in_cycle) }
    }
}

/// `galley` with each corner of its glyphs coloured by the band at
/// `band_centre`, so that the band crosses the letters themselves, between
/// their corners too.
fn swept(mut galley: Arc<Galley>, band_centre: f32) -> Arc<Galley> {
    let width = galley.size().x;
    let galley_mut = Arc::make_mut(&mut galley);
    for placed_row in &mut galley_mut.rows {
        let row_left = placed_row.pos.x;
        let row = Arc::make_mut(&mut placed_row.row);
        let glyph_vertex_range = row.visuals.glyph_vertex_range.clone();
        for vertex in &mut row.visuals.mesh.vertices[glyph_vertex_range] {
            vertex.color = swept_colour((row_left + vertex.pos.x) / width, band_centre);
        }
    }
    galley
}

/// The colour at `position`, a share of the word's width from its left,
/// while the band is centred on `band_centre`: the glow at its centre,
/// fading to yellow at its edges, along a cosine.
fn swept_colour(position: f32, band_centre: f32) -> Color32 {
    let distance = (position - band_centre).abs() / (BAND_WIDTH / 2.0);
    if distance >= 1.0 {
        return YELLOW;
    }
    let glow = (1.0 + (std::f32::consts::PI * distance).cos()) / 2.0;
    YELLOW.lerp_to_gamma(GLOW, glow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_starts_crossing_just_before_the_word() {
        // Exercise and verify
        assert_eq!(sweep_phase(0.0), SweepPhase::Crossing { band_centre: -BAND_WIDTH / 2.0 });
    }

    #[test]
    fn the_band_is_on_the_middle_of_the_word_halfway_through_its_crossing() {
        // Exercise
        let phase = sweep_phase(0.7);

        // Verify
        let SweepPhase::Crossing { band_centre } = phase else {
            panic!("the band is not crossing: {phase:?}");
        };
        assert!((band_centre - 0.5).abs() < 1e-5, "{band_centre}");
    }

    #[test]
    fn the_word_rests_until_the_next_crossing_once_the_band_has_crossed_it() {
        // Exercise
        let phase = sweep_phase(1.6);

        // Verify
        let SweepPhase::Resting { remaining } = phase else {
            panic!("the word is not resting: {phase:?}");
        };
        assert!((remaining.as_secs_f64() - 0.6).abs() < 1e-9, "{remaining:?}");
    }

    #[test]
    fn the_band_crosses_again_after_the_rest() {
        // Exercise
        let phase = sweep_phase(2.2 + 0.7);

        // Verify
        let SweepPhase::Crossing { band_centre } = phase else {
            panic!("the band is not crossing: {phase:?}");
        };
        assert!((band_centre - 0.5).abs() < 1e-5, "{band_centre}");
    }

    #[test]
    fn the_letters_under_the_band_s_centre_glow() {
        // Exercise and verify
        assert_eq!(swept_colour(0.4, 0.4), GLOW);
    }

    #[test]
    fn the_letters_beside_the_band_stay_yellow() {
        // Exercise and verify
        assert_eq!(swept_colour(0.9, 0.4), YELLOW);
    }

    #[test]
    fn the_letters_near_the_band_s_edge_are_between_yellow_and_the_glow() {
        // Exercise
        let colour = swept_colour(0.5, 0.4);

        // Verify
        assert!(colour.b() > YELLOW.b() && colour.b() < GLOW.b(), "{colour:?}");
    }

    #[test]
    fn the_word_painted_halfway_through_the_crossing_has_letters_that_glow() {
        // Setup SUT
        let context = eframe::egui::Context::default();
        Typeface::install(&context);

        // Exercise
        let raw_input = eframe::egui::RawInput { time: Some(0.7), ..eframe::egui::RawInput::default() };
        let mut full_output = context.run_ui(raw_input, |ui| waiting_word(ui, "Waiting"));
        full_output.textures_delta.clear();

        // Verify
        let painted_colours: Vec<Color32> = context
            .tessellate(full_output.shapes, full_output.pixels_per_point)
            .into_iter()
            .filter_map(|clipped_primitive| match clipped_primitive.primitive {
                eframe::egui::epaint::Primitive::Mesh(mesh) => Some(mesh.vertices),
                eframe::egui::epaint::Primitive::Callback(_) | eframe::egui::epaint::Primitive::Clear(_) => None,
            })
            .flatten()
            .map(|vertex| vertex.color)
            .collect();
        assert!(painted_colours.contains(&YELLOW), "no letter stays yellow");
        assert!(painted_colours.iter().any(|colour| colour.b() > 0x80), "no letter glows: {painted_colours:?}");
    }
}
