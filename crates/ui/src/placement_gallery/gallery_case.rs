use cyrano_ai_support_session::{Language, State};
use eframe::egui::Vec2;

/// One image of the placement gallery: a made-up screen of `screen_size`
/// points, with the desktop app showing `state` on it in `language`. The
/// screenshot has a pixel per point, so a target's pixels are the overlay's
/// points.
pub(crate) struct GalleryCase {
    /// The image's file name, without its extension: lowercase words joined
    /// by hyphens.
    pub(crate) name: &'static str,
    /// What the case shows, in one line of English, for the gallery's index.
    pub(crate) description: &'static str,
    pub(crate) screen_size: Vec2,
    pub(crate) state: State,
    pub(crate) language: Language,
}
