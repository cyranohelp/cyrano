use cyrano_ai_support_session::Problem;
use cyrano_theme::{SECONDARY_TEXT, TEXT};
use eframe::egui::Painter;

use crate::panel::badge::Badge;
use crate::panel::heading::Heading;
use crate::panel::icon::Icon;
use crate::panel::panel_painter::PanelPainter;
use crate::text::UserInterfaceText;
use crate::theme::{BORDER_WIDTH, TEXT_SIZE, TITLE_SIZE};
use cyrano_theme::Typeface;

/// The canvas's height of "cannot help".
const CANNOT_HELP_HEIGHT: f32 = 140.0;

/// "Done!" and what was achieved, briefly: the AI support session ends by itself, or
/// at once with its "Close" pill.
pub(crate) fn paint_done_panel(panel_painter: &mut PanelPainter<'_>, message: Option<&str>) {
    Heading {
        badge: Some(Badge::SuccessIcon(Icon::Check)),
        title: panel_painter.user_interface_text().done,
        detail: message,
        line_gap: 4.0,
        inset: 0.0,
        max_lines: None,
    }
    .paint(panel_painter);
}

/// "Not heard" and what to do: its "Cancel" and "Try again" are pills.
pub(crate) fn paint_not_heard_panel(panel_painter: &mut PanelPainter<'_>) {
    let user_interface_text = panel_painter.user_interface_text();
    message(panel_painter, user_interface_text.not_heard, user_interface_text.not_heard_hint);
}

/// The problem phase has no design of its own but for the screen's problems:
/// it follows "not heard". The problems that trying again cannot fix say what the user must do instead.
/// Its "Close", and "Try again" when it may help, are pills.
pub(crate) fn paint_problem_panel(panel_painter: &mut PanelPainter<'_>, problem: Problem) {
    let user_interface_text = panel_painter.user_interface_text();
    let (title, hint) = match problem {
        Problem::AllowanceExhausted => {
            (user_interface_text.allowance_exhausted, user_interface_text.allowance_exhausted_hint)
        }
        Problem::DesktopAppOutdated => {
            (user_interface_text.desktop_app_outdated, user_interface_text.desktop_app_outdated_hint)
        }
        Problem::SignedOut => (user_interface_text.signed_out, user_interface_text.signed_out_hint),
        Problem::NoPlan => (user_interface_text.no_plan, user_interface_text.no_plan_hint),
        Problem::ConversationExpired => {
            (user_interface_text.conversation_expired, user_interface_text.conversation_expired_hint)
        }
        Problem::ProviderKeyRefused => {
            (user_interface_text.provider_key_refused, user_interface_text.provider_key_refused_hint)
        }
        Problem::ReasoningLevelRefused => {
            (user_interface_text.reasoning_level_refused, user_interface_text.reasoning_level_refused_hint)
        }
        Problem::Other => (user_interface_text.problem, user_interface_text.problem_hint),
        Problem::ScreenNotShared => {
            return screen_problem(
                panel_painter,
                user_interface_text.screen_not_shared,
                user_interface_text.screen_not_shared_hint,
            );
        }
        Problem::OtherScreenShared => {
            return screen_problem(
                panel_painter,
                user_interface_text.other_screen_shared,
                user_interface_text.other_screen_shared_hint,
            );
        }
    };
    message(panel_painter, title, hint);
}

/// That the desktop app saw no screen, or another than the one it covers,
/// beside the attention disc, and how to let it see the right one, as the
/// canvas draws the screen not shared.
fn screen_problem(panel_painter: &mut PanelPainter<'_>, title: &str, hint: &str) {
    Heading {
        badge: Some(Badge::Icon(Icon::Exclamation)),
        title,
        detail: Some(hint),
        line_gap: 4.0,
        inset: 0.0,
        max_lines: None,
    }
    .paint(panel_painter);
}

/// The heading of the update offer titled `title`: the yellow status disc
/// with an arrow down beside the title, with no hint, as the canvas draws
/// it.
fn update_offer_heading(title: &str) -> Heading<'_> {
    Heading {
        badge: Some(Badge::Icon(Icon::Download)),
        title,
        detail: None,
        line_gap: 4.0,
        inset: 0.0,
        max_lines: None,
    }
}

/// The height of the update offer's panel `width` wide, padded by
/// `padding`, border included, as painting it adds up: it opens from idle.
pub(crate) fn update_offer_height(
    painter: &Painter,
    width: f32,
    padding: f32,
    user_interface_text: &UserInterfaceText,
) -> f32 {
    let content_width = width - 2.0 * (BORDER_WIDTH + padding);
    2.0 * (BORDER_WIDTH + padding)
        + update_offer_heading(user_interface_text.update_offer_title).height(painter, content_width)
}

/// That a new version of Cyrano is ready: its "Later" and "Install now"
/// are pills.
pub(crate) fn paint_update_offer_panel(panel_painter: &mut PanelPainter<'_>) {
    update_offer_heading(panel_painter.user_interface_text().update_offer_title).paint(panel_painter);
}

/// "Cannot help" and what to try instead: its "Close" is a pill.
pub(crate) fn paint_cannot_help_panel(panel_painter: &mut PanelPainter<'_>) {
    let user_interface_text = panel_painter.user_interface_text();
    panel_painter.keep_height(CANNOT_HELP_HEIGHT);
    message(panel_painter, user_interface_text.cannot_help, user_interface_text.cannot_help_hint);
}

/// A title and a secondary line.
fn message(panel_painter: &mut PanelPainter<'_>, title: &str, hint: &str) {
    panel_painter.text(title, Typeface::bold(TITLE_SIZE), TEXT);
    panel_painter.gap(6.0);
    panel_painter.text(hint, Typeface::regular(TEXT_SIZE), SECONDARY_TEXT);
}
