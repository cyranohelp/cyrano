//! The design system's palette, one constant each, for every window of the
//! desktop app. The support app's stylesheet, `packages/support-app/src/supportApp.css`,
//! repeats them in its `:root` under the same names: change both together.
//!
//! Yellow is the app's primary colour: Cyrano, the main action, focus, what
//! is chosen, and what needs attention or is pending. Red and green say an
//! outcome, and red also a danger: a caution of the Danger or Scam level;
//! everything else is grey.

use eframe::egui::Color32;

pub const YELLOW: Color32 = Color32::from_rgb(0xFF, 0xD6, 0x0A);
/// A yellow button under the pointer.
pub const YELLOW_HOVER: Color32 = Color32::from_rgb(0xFF, 0xE0, 0x4D);
/// Yellow, dimmed onto the ink: selected text, and the fill of what is
/// chosen.
pub const YELLOW_SELECTION: Color32 = Color32::from_rgb(0x4A, 0x41, 0x14);
/// What failed or is removed: an error, a refused key, the bin, ending a
/// remote support session, one that could not connect. And what is a danger:
/// the ring, the panel's border and the badge of a caution of the Danger or
/// Scam level, and the Scam level's band.
pub const RED: Color32 = Color32::from_rgb(0xF2, 0x3C, 0x3C);
/// What worked: a key that works, a permission granted, a key received, a
/// helper present. As light and as vivid as the red.
pub const GREEN: Color32 = Color32::from_rgb(0x2A, 0xA5, 0x3B);
/// Window background, the screen's dimming, and text on yellow.
pub const INK: Color32 = Color32::from_rgb(0x14, 0x16, 0x1A);
/// A step lighter than the ink: fields, rows, cards and the initials' tiles.
pub const SURFACE: Color32 = Color32::from_rgb(0x1E, 0x21, 0x26);
/// A step up from the surface: as a fill, anything under the pointer, a
/// disabled button, a key cap, a neutral status disc; as a line, a window's
/// border, a field's at rest and an initial's tile, never a control's
/// outline.
pub const RAISED: Color32 = Color32::from_rgb(0x3A, 0x3F, 0x47);
pub const TEXT: Color32 = Color32::WHITE;
/// Secondary text, and the icon and label of a status or of something off.
pub const SECONDARY_TEXT: Color32 = Color32::from_rgb(0xC8, 0xCC, 0xD2);
/// The outline of secondary buttons, icon buttons and pills; notes, and
/// disabled text and icons.
pub const OUTLINE: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xA8);
