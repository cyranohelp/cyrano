use cyrano_ai_support_session::Helper;
use eframe::egui::Painter;

use crate::panel::badge::Badge;
use crate::panel::heading::Heading;
use crate::panel::icon::Icon;
use crate::panel::panel_painter::PanelPainter;
use crate::text::RemoteSupportSessionText;
use crate::theme::BORDER_WIDTH;

/// The heading of the missed call titled `title`: the yellow status disc of
/// a helper call beside the title and `hint`, what the user can do, as the
/// outcomes of a remote support session show theirs.
fn missed_call_heading<'a>(title: &'a str, hint: &'a str) -> Heading<'a> {
    Heading {
        badge: Some(Badge::Icon(Icon::AnswerHandset)),
        title,
        detail: Some(hint),
        line_gap: 4.0,
        inset: 0.0,
        max_lines: None,
    }
}

/// The height of the missed call's panel `width` wide, padded by `padding`,
/// border included, as painting it adds up: a missed call that came while
/// the user was busy shows once the panel is free, from idle.
pub(crate) fn missed_call_height(
    painter: &Painter,
    width: f32,
    padding: f32,
    helper: &Helper,
    remote_support_session_text: &RemoteSupportSessionText,
) -> f32 {
    let content_width = width - 2.0 * (BORDER_WIDTH + padding);
    let (title, hint) = missed_call_texts(helper, remote_support_session_text);
    let heading_height = missed_call_heading(&title, &hint).height(painter, content_width);
    2.0 * (BORDER_WIDTH + padding) + heading_height
}

/// The missed call of `helper`, whom the user calls back by phone. Its
/// buttons are its pills.
pub(crate) fn paint_missed_call_panel(panel_painter: &mut PanelPainter<'_>, helper: &Helper) {
    let remote_support_session_text = panel_painter.user_interface_text().remote_support_session;
    let (title, hint) = missed_call_texts(helper, remote_support_session_text);
    missed_call_heading(&title, &hint).paint(panel_painter);
}

/// The missed call's title and hint, with the name of `helper`.
fn missed_call_texts(helper: &Helper, remote_support_session_text: &RemoteSupportSessionText) -> (String, String) {
    (
        RemoteSupportSessionText::with_name(remote_support_session_text.missed_call_title_template, &helper.name),
        RemoteSupportSessionText::with_name(remote_support_session_text.missed_call_hint_template, &helper.name),
    )
}
