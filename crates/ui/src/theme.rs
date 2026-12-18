//! The panel's and the overlay's own tokens. The design system's colours are
//! in `cyrano-theme`.

use cyrano_theme::INK;
use eframe::egui::Color32;

/// 60% of the ink, around a target.
pub(crate) const TARGET_DIMMING: Color32 = Color32::from_rgba_unmultiplied_const(INK.r(), INK.g(), INK.b(), 153);
/// A dark red, 80% opaque, around a target, or over the whole screen without
/// one, at a caution of the Scam level.
pub(crate) const SCAM_DIMMING: Color32 = Color32::from_rgba_unmultiplied_const(0x6E, 0x0C, 0x0C, 204);
/// 45% of the ink, over the whole screen while the desktop app looks at it.
pub(crate) const LOOKING_DIMMING: Color32 = Color32::from_rgba_unmultiplied_const(INK.r(), INK.g(), INK.b(), 115);

/// Every panel is this wide, border included, but for the connected remote
/// support session's smaller window. One width for all, so that the panel
/// does not change width from one step to the next: as wide as a caution's
/// warning and an indication's detail need, which also leaves room for the
/// pills of every language in one row, with a short name to call.
pub(crate) const PANEL_WIDTH: f32 = 520.0;
/// The listening panel's height, border included, which the looking panel
/// keeps so that the window does not change size.
pub(crate) const LISTENING_PANEL_HEIGHT: f32 = 340.0;
/// At the bottom of the listening panel, the voice wave and "I'm done"; in
/// the same place in the looking panel, what the user said.
pub(crate) const LISTENING_CONTROLS_HEIGHT: f32 = 150.0;
pub(crate) const BORDER_WIDTH: f32 = 3.0;
/// Inside the border of a step's and an indication's box.
pub(crate) const STEP_PADDING: f32 = 20.0;
pub(crate) const PANEL_RADIUS: u8 = 24;
/// The speech bubble's tail, which stands out of the box towards the mascot.
pub(crate) const TAIL_WIDTH: f32 = 40.0;
pub(crate) const TAIL_HEIGHT: f32 = 28.0;
/// The design system's L button: the floating window's main actions, which
/// older users read at arm's length.
pub(crate) const BUTTON_RADIUS: u8 = 16;
pub(crate) const BUTTON_HEIGHT: f32 = 68.0;
pub(crate) const BUTTON_LABEL_SIZE: f32 = 24.0;
pub(crate) const BUTTON_ICON_SIZE: f32 = 24.0;
pub(crate) const BUTTON_ICON_GAP: f32 = 12.0;
/// The design system's sizes of the panel's text: the titles, and the rest.
pub(crate) const TITLE_SIZE: f32 = 36.0;
pub(crate) const TEXT_SIZE: f32 = 24.0;
/// The band across the top of the box at a caution of the Scam level, and
/// its label's size.
pub(crate) const BAND_HEIGHT: f32 = 48.0;
pub(crate) const BAND_LABEL_SIZE: f32 = 20.0;
/// The status disc beside a title, and its icon.
pub(crate) const BADGE_DIAMETER: f32 = 56.0;
pub(crate) const BADGE_ICON_SIZE: f32 = 32.0;
pub(crate) const BADGE_GAP: f32 = 20.0;
/// The small buttons outside the box: "Cancel", "Close", the actions on the
/// window itself.
pub(crate) const PILL_HEIGHT: f32 = 44.0;
/// From the box's border to its pills, and between two pills.
pub(crate) const PILL_GAP: f32 = 10.0;
/// The band that the pills take beside the box, gap included.
pub(crate) const PILLS_BAND: f32 = PILL_GAP + PILL_HEIGHT;
