use cyrano_theme::{TEXT, Typeface};
use eframe::egui::text::LayoutJob;
use eframe::egui::{Align, FontId, TextFormat};

use crate::settings_theme::BODY_SIZE;

/// `instruction`, then `place` in the system's settings, in bold, its lines
/// aligned as `alignment` says.
pub(crate) fn place_instruction(instruction: &str, place: &str, alignment: Align) -> LayoutJob {
    let mut place_layout_job = LayoutJob { halign: alignment, ..LayoutJob::default() };
    let format = |font_id: FontId| TextFormat { font_id, color: TEXT, ..TextFormat::default() };
    place_layout_job.append(instruction, 0.0, format(Typeface::regular(BODY_SIZE)));
    place_layout_job.append(place, 6.0, format(Typeface::bold(BODY_SIZE)));
    place_layout_job
}
