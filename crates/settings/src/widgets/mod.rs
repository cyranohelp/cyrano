//! The form's widgets, in the design system's look.

mod choice_field;
mod choice_tiles;
mod field_look;
mod focus_ring;
mod form_look;
mod form_row;
mod icon_button;
mod level_bars;
mod line_icon;
mod menu_style;
mod note;
mod notice;
mod numbered_instruction;
mod settings_button;
mod shortcut_fields;
mod single_line_edit;
mod small_field;
mod switch;
mod text_field_with_menu;
mod usage_bar;

pub(crate) use choice_field::choice_field;
pub(crate) use choice_tiles::{TileLook, choice_tiles};
pub(crate) use field_look::FieldLook;
pub(crate) use focus_ring::focus_ring;
pub(crate) use form_look::FormLook;
pub(crate) use form_row::form_row;
pub(crate) use icon_button::{IconButtonLook, icon_button};
pub(crate) use level_bars::{level_bars, level_bars_width};
pub(crate) use line_icon::LineIcon;
pub(crate) use note::note;
pub(crate) use notice::{StatusDisc, StatusTone, row_status_line, status_line, tone_colour};
pub(crate) use numbered_instruction::numbered_instruction;
pub(crate) use settings_button::{ButtonLook, main_button, settings_button, settings_button_with_icon};
pub(crate) use shortcut_fields::{
    ShortcutFieldText, bound_trigger_field, needs_fn_on_a_macbook, shortcut_field, shortcut_label,
};
pub(crate) use single_line_edit::{single_line_edit, single_line_edit_with_end_room};
pub(crate) use small_field::small_field;
pub(crate) use switch::switch;
pub(crate) use text_field_with_menu::text_field_with_menu;
pub(crate) use usage_bar::usage_bar;
