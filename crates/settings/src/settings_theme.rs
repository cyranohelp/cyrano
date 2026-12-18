//! The settings window's own tokens, from the design system. Its colours are
//! in `cyrano-theme`; its sizes are those for a window read at a desk: M
//! fields and S buttons, larger than a desktop's own, for a user who sees
//! and points less well.

use crate::widgets::{FieldLook, FormLook};

pub(crate) const TITLE_SIZE: f32 = 30.0;
/// Labels, fields, notes, statuses, links, tiles and buttons.
pub(crate) const BODY_SIZE: f32 = 17.0;
/// Names in rows, and instructions.
pub(crate) const NAME_SIZE: f32 = 20.0;
/// The details under a name in a row, and the version.
pub(crate) const DETAIL_SIZE: f32 = 14.0;

/// The M field: a text field's, a menu's or a choice tile's corners and
/// height.
pub(crate) const CONTROL_RADIUS: u8 = 14;
pub(crate) const CONTROL_HEIGHT: f32 = 52.0;
/// Every outline of a control, whole points wide: egui takes it off a text
/// field's margins, which are whole points, so a fractional width would move
/// their text when they are hovered or focused.
pub(crate) const OUTLINE_WIDTH: f32 = 2.0;
/// The keyboard focus: a yellow ring this wide, this far outside the
/// control. Fields show it with their border instead.
pub(crate) const FOCUS_RING_WIDTH: f32 = 3.0;
pub(crate) const FOCUS_RING_GAP: f32 = 3.0;

/// The design system's S button, every button of the settings window and
/// of the setup wizard, and its S field, the one beside S buttons, as tall
/// as they are.
pub(crate) const SMALL_HEIGHT: f32 = 44.0;
pub(crate) const SMALL_RADIUS: u8 = 12;
pub(crate) const SMALL_FIELD_LOOK: FieldLook =
    FieldLook { height: SMALL_HEIGHT, font_size: BODY_SIZE, horizontal_margin: 12 };

/// The design system's row, of a helper or a permission.
pub(crate) const ROW_HEIGHT: f32 = 76.0;
pub(crate) const ROW_RADIUS: u8 = 16;

pub(crate) const SIDEBAR_WIDTH: f32 = 248.0;
pub(crate) const PAGE_MARGIN: i8 = 40;
/// Above the page's title and below its last field.
pub(crate) const PAGE_VERTICAL_MARGIN: i8 = 32;
pub(crate) const ROW_GAP: f32 = 22.0;
pub(crate) const SETTINGS_FORM_LOOK: FormLook = FormLook {
    label_column_width: 136.0,
    label_gap: 20.0,
    row_gap: ROW_GAP,
    key_cap_height: 36.0,
    key_cap_min_width: 56.0,
};
pub(crate) const SETTINGS_FIELD_LOOK: FieldLook =
    FieldLook { height: CONTROL_HEIGHT, font_size: BODY_SIZE, horizontal_margin: 16 };
