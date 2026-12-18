use cyrano_ai_support_session::{CautionLevel, Phase};
use cyrano_theme::{TEXT, Typeface};
use eframe::egui::Painter;

use crate::panel::indication::paint_indication_panel::{LINE_GAP, TITLE_LINES, suggested_action_buttons_height};
use crate::panel::indication::paint_paging_row::PAGING_ROW_HEIGHT;
use crate::panel::panel_painter::panel_layout_job;
use crate::panel::step_panels::HEADING_INSET;
use crate::theme::{BADGE_DIAMETER, BADGE_GAP, BAND_HEIGHT, BORDER_WIDTH, STEP_PADDING, TEXT_SIZE, TITLE_SIZE};

/// How many lines of detail a page shows at least: fewer would turn too often
/// to read, rather than cover a little of the target.
const SHORTEST_PAGE_LINES: f32 = 2.0;

/// The shortest box, border included, in which the indication of `phase`
/// pages in a panel `panel_width` wide: its band or its badge beside its
/// title, two lines of its detail, the paging row and its suggested
/// actions, laid out as `paint_indication_panel` lays them out; none for any
/// other phase, whose panel does not page.
pub(crate) fn shortest_paged_box_height(painter: &Painter, phase: &Phase, panel_width: f32) -> f32 {
    let Phase::Indication { indication, .. } = phase else {
        return 0.0;
    };
    let (band_height, badge_width) = match indication.caution_level {
        Some(CautionLevel::Scam) => (BAND_HEIGHT, 0.0),
        Some(CautionLevel::Confirm | CautionLevel::Danger) => (0.0, BADGE_DIAMETER + BADGE_GAP),
        None => (0.0, 0.0),
    };
    let text_width = panel_width - 2.0 * (BORDER_WIDTH + STEP_PADDING) - 2.0 * HEADING_INSET - badge_width;
    let mut title_layout_job = panel_layout_job(&indication.text, Typeface::bold(TITLE_SIZE), TEXT, text_width);
    title_layout_job.wrap.max_rows = TITLE_LINES;
    let title_height = painter.layout_job(title_layout_job).size().y;
    2.0 * (BORDER_WIDTH + STEP_PADDING)
        + band_height
        + HEADING_INSET
        + title_height
        + LINE_GAP
        + SHORTEST_PAGE_LINES * Typeface::line_height(TEXT_SIZE)
        + PAGING_ROW_HEIGHT
        + suggested_action_buttons_height(indication.suggested_actions.len())
}
