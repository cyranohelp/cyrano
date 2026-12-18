use cyrano_theme::{GREEN, INK, RED, Typeface, YELLOW};
use eframe::egui::{Align2, Rect, Sense, Ui, Vec2};

use crate::settings_theme::BODY_SIZE;
use crate::widgets::line_icon::LineIcon;

/// The design system's S status disc, in rows and lists: a filled disc with
/// an ink icon or number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StatusDisc {
    /// A tick on green: granted.
    Success,
    /// A cross on red: denied.
    Failure,
    /// An exclamation mark on yellow: waiting for the user.
    Attention,
    /// An instruction's number on yellow.
    Number(u8),
}

const DISC_SIZE: f32 = 28.0;
const ICON_SIZE: f32 = 16.0;
/// On the icon's grid of 24, as the design system draws a small disc's icon.
const ICON_LINE_WIDTH: f32 = 3.4;

impl StatusDisc {
    /// Allocates the disc's square in `ui` and paints it there.
    pub(crate) fn show(self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(DISC_SIZE), Sense::hover());
        let fill = match self {
            StatusDisc::Success => GREEN,
            StatusDisc::Failure => RED,
            StatusDisc::Attention | StatusDisc::Number(_) => YELLOW,
        };
        let painter = ui.painter();
        painter.circle_filled(rect.center(), DISC_SIZE / 2.0, fill);
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIZE));
        match self {
            StatusDisc::Success => LineIcon::Tick.paint(painter, icon_rect, INK, ICON_LINE_WIDTH),
            StatusDisc::Failure => LineIcon::Close.paint(painter, icon_rect, INK, ICON_LINE_WIDTH),
            StatusDisc::Attention => LineIcon::Exclamation.paint(painter, icon_rect, INK, ICON_LINE_WIDTH),
            StatusDisc::Number(number) => {
                painter.text(rect.center(), Align2::CENTER_CENTER, number.to_string(), Typeface::bold(BODY_SIZE), INK);
            }
        }
    }
}
