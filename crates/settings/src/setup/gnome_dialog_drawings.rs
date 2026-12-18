//! Drawings of GNOME's two dialogs that the desktop portal shows, in GNOME's
//! own light colours and words, each with the button to press ringed in
//! yellow, so that the user knows them when they come up.

use cyrano_theme::{Typeface, YELLOW};
use eframe::egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::text::SetupWizardText;
use crate::widgets::LineIcon;

/// GNOME's own colours for its dialogs: the dialog, its text, a list's box
/// and lines, a secondary text, a plain button, and the accent of the
/// suggested one, of a selection and of a ticked box.
const DIALOG_FILL: Color32 = Color32::from_rgb(0xFA, 0xFA, 0xFA);
const DIALOG_TEXT: Color32 = Color32::from_rgb(0x2E, 0x34, 0x36);
const LIST_FILL: Color32 = Color32::WHITE;
const LIST_BORDER: Color32 = Color32::from_rgb(0xD8, 0xD4, 0xD0);
const KEY_TEXT: Color32 = Color32::from_rgb(0x5E, 0x5C, 0x64);
const BUTTON_FILL: Color32 = Color32::from_rgb(0xE6, 0xE4, 0xE1);
const ACCENT: Color32 = Color32::from_rgb(0x35, 0x84, 0xE4);
/// The desktop's blue in the drawing of the shared screen.
const SCREEN_FILL: Color32 = Color32::from_rgb(0x35, 0x59, 0x7A);

const HEIGHT: f32 = 160.0;
const PADDING: f32 = 12.0;
const TEXT_SIZE: f32 = 12.0;
const SMALL_TEXT_SIZE: f32 = 11.0;
const LIST_ROW_HEIGHT: f32 = 26.0;
const BUTTON_HEIGHT: f32 = 28.0;
const BUTTON_GAP: f32 = 8.0;
const SCREEN_SIZE: [f32; 2] = [76.0, 46.0];
const CHECKBOX_SIZE: f32 = 14.0;

/// "Add Keyboard Shortcuts", listing the shortcut's `description` and its
/// `keys`, with "Add" ringed.
pub(crate) fn add_keyboard_shortcuts_drawing(
    ui: &mut Ui,
    setup_wizard_text: &SetupWizardText,
    (description, keys): (&str, &str),
) {
    let (painter, inner) = dialog(ui, setup_wizard_text.gnome_add_keyboard_shortcuts);
    let list = Rect::from_center_size(
        pos2(inner.center().x, (inner.top() + inner.bottom() - BUTTON_HEIGHT) / 2.0 + TEXT_SIZE / 2.0),
        vec2(inner.width(), LIST_ROW_HEIGHT),
    );
    painter.rect(list, CornerRadius::same(6), LIST_FILL, Stroke::new(1.0, LIST_BORDER), StrokeKind::Inside);
    let font_id = Typeface::regular(TEXT_SIZE);
    painter.text(
        pos2(list.left() + 8.0, list.center().y),
        Align2::LEFT_CENTER,
        description,
        font_id.clone(),
        DIALOG_TEXT,
    );
    painter.text(pos2(list.right() - 8.0, list.center().y), Align2::RIGHT_CENTER, keys, font_id, KEY_TEXT);
    buttons(&painter, inner, setup_wizard_text.gnome_cancel, setup_wizard_text.gnome_add);
}

/// "Share Screen", with a screen chosen, "Remember this selection" ticked,
/// and "Share" ringed.
pub(crate) fn share_screen_drawing(ui: &mut Ui, setup_wizard_text: &SetupWizardText) {
    let (painter, inner) = dialog(ui, setup_wizard_text.gnome_share_screen);
    let middle_top = inner.top() + TEXT_SIZE + 14.0;
    let screen = Rect::from_min_size(pos2(inner.center().x - SCREEN_SIZE[0] / 2.0, middle_top), SCREEN_SIZE.into());
    painter.rect(screen, CornerRadius::same(6), LIST_FILL, Stroke::new(2.0, ACCENT), StrokeKind::Inside);
    painter.rect_filled(screen.shrink(6.0), CornerRadius::same(2), SCREEN_FILL);
    let remember = painter.layout_no_wrap(
        setup_wizard_text.gnome_remember_this_selection.to_string(),
        Typeface::regular(SMALL_TEXT_SIZE),
        DIALOG_TEXT,
    );
    let line_width = CHECKBOX_SIZE + 6.0 + remember.size().x;
    let line_centre_y = screen.bottom() + 8.0 + CHECKBOX_SIZE / 2.0;
    let checkbox = Rect::from_min_size(
        pos2(inner.center().x - line_width / 2.0, line_centre_y - CHECKBOX_SIZE / 2.0),
        vec2(CHECKBOX_SIZE, CHECKBOX_SIZE),
    );
    painter.rect_filled(checkbox, CornerRadius::same(3), ACCENT);
    LineIcon::Tick.paint(&painter, checkbox.shrink(2.0), Color32::WHITE, 4.0);
    let remember_top_left = pos2(checkbox.right() + 6.0, line_centre_y - remember.size().y / 2.0);
    painter.galley(remember_top_left, remember, DIALOG_TEXT);
    buttons(&painter, inner, setup_wizard_text.gnome_cancel, setup_wizard_text.gnome_share);
}

/// Allocates the dialog across `ui`, paints it with its title, and gives its
/// painter and the inside of its padding.
fn dialog(ui: &mut Ui, title: &str) -> (Painter, Rect) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(10), DIALOG_FILL);
    let inner = rect.shrink(PADDING);
    painter.text(
        pos2(inner.center().x, inner.top()),
        Align2::CENTER_TOP,
        title,
        Typeface::bold(TEXT_SIZE),
        DIALOG_TEXT,
    );
    (painter, inner)
}

/// The dialog's two buttons across its bottom: `cancel`, plain, and
/// `confirm`, suggested and ringed in yellow, as the button to press.
fn buttons(painter: &Painter, inner: Rect, cancel: &str, confirm: &str) {
    let width = (inner.width() - BUTTON_GAP) / 2.0;
    let top = inner.bottom() - BUTTON_HEIGHT;
    let cancel_rect = Rect::from_min_size(pos2(inner.left(), top), vec2(width, BUTTON_HEIGHT));
    let confirm_rect = Rect::from_min_size(pos2(inner.right() - width, top), vec2(width, BUTTON_HEIGHT));
    button(painter, cancel_rect, cancel, BUTTON_FILL, DIALOG_TEXT);
    // A ring 3 points wide, 2 points outside the button, as the canvas's
    // box shadows draw it.
    painter.rect_stroke(confirm_rect.expand(3.5), CornerRadius::same(9), Stroke::new(3.0, YELLOW), StrokeKind::Middle);
    button(painter, confirm_rect, confirm, ACCENT, Color32::WHITE);
}

fn button(painter: &Painter, rect: Rect, label: &str, fill: Color32, text_colour: Color32) {
    painter.rect_filled(rect, CornerRadius::same(6), fill);
    let centre: Pos2 = rect.center();
    painter.text(centre, Align2::CENTER_CENTER, label, Typeface::bold(TEXT_SIZE), text_colour);
}
