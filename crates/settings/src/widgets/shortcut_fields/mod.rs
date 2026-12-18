//! The shortcut field, which records a new key combination, and the field
//! that shows a trigger that the desktop bound, which nothing in the window
//! can change.

mod bound_trigger_field;
mod code_name;
mod shortcut_field;
#[cfg(target_os = "linux")]
mod special_key_reader;

pub(crate) use bound_trigger_field::bound_trigger_field;
pub(crate) use shortcut_field::{ShortcutFieldText, needs_fn_on_a_macbook, shortcut_field, shortcut_label};
