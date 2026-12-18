use cyrano_theme::{GREEN, INK, SURFACE, YELLOW};
use eframe::egui::{Rect, Sense, Ui, Vec2, pos2};

use crate::widgets::LineIcon;

const DISC_SIZE: f32 = 120.0;
const ICON_SIZE: f32 = 56.0;
const BADGE_SIZE: f32 = 44.0;
const BADGE_RING: f32 = 4.0;
/// How far the badge reaches past the disc's corner.
const BADGE_OVERHANG: f32 = 2.0;

/// The large picture of a permission on the setup wizard's pages: its icon
/// on a round disc, and once it is granted a green badge with a tick.
pub(crate) fn pictured_permission(ui: &mut Ui, icon: LineIcon, granted: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(DISC_SIZE), Sense::hover());
    let painter = ui.painter();
    painter.circle_filled(rect.center(), DISC_SIZE / 2.0, SURFACE);
    icon.paint(painter, Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIZE)), YELLOW, 2.0);
    if granted {
        let badge_centre =
            pos2(rect.right() + BADGE_OVERHANG - BADGE_SIZE / 2.0, rect.bottom() + BADGE_OVERHANG - BADGE_SIZE / 2.0);
        painter.circle_filled(badge_centre, BADGE_SIZE / 2.0, INK);
        painter.circle_filled(badge_centre, BADGE_SIZE / 2.0 - BADGE_RING, GREEN);
        let tick_rect = Rect::from_center_size(badge_centre, Vec2::splat(22.0));
        LineIcon::Tick.paint(painter, tick_rect, INK, 3.0);
    }
}
