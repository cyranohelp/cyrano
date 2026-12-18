use cyrano_theme::{GREEN, INK, RAISED, RED, TEXT, YELLOW};
use eframe::egui::{Painter, Pos2, pos2};

use crate::panel::icon::Icon;
use crate::theme::BADGE_DIAMETER;
use cyrano_theme::Typeface;

/// The status disc at the start of a panel's heading, the design system's M.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Badge {
    /// The step's number, in ink on yellow.
    Number(u32),
    /// An icon in ink on yellow: a recovery step, or what needs attention.
    Icon(Icon),
    /// An icon in ink on green: success.
    SuccessIcon(Icon),
    /// An icon in ink on red: what failed.
    FailureIcon(Icon),
    /// An icon in ink on red: a danger, as a caution of the Danger level.
    DangerIcon(Icon),
    /// An icon in white on raised: something that is over.
    MutedIcon(Icon),
}

impl Badge {
    /// Paints the badge centred on `centre`.
    pub(crate) fn paint(self, painter: &Painter, centre: Pos2) {
        let fill = match self {
            Badge::Number(_) | Badge::Icon(_) => YELLOW,
            Badge::SuccessIcon(_) => GREEN,
            Badge::FailureIcon(_) | Badge::DangerIcon(_) => RED,
            Badge::MutedIcon(_) => RAISED,
        };
        painter.circle_filled(centre, BADGE_DIAMETER / 2.0, fill);
        match self {
            Badge::Number(number) => {
                let galley = painter.layout_no_wrap(number.to_string(), Typeface::bold(30.0), INK);
                let top_left = pos2(centre.x - galley.size().x / 2.0, centre.y - galley.size().y / 2.0);
                painter.galley(top_left, galley, INK);
            }
            Badge::Icon(icon) | Badge::SuccessIcon(icon) | Badge::FailureIcon(icon) | Badge::DangerIcon(icon) => {
                icon.paint_in_badge(painter, centre, INK);
            }
            Badge::MutedIcon(icon) => icon.paint_in_badge(painter, centre, TEXT),
        }
    }

    /// The step's badge: its number, or the way-back icon for a recovery step.
    pub(crate) fn for_step(number: u32, recovery: bool) -> Badge {
        if recovery { Badge::Icon(Icon::Back) } else { Badge::Number(number) }
    }
}
