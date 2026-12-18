use std::sync::Arc;

use cyrano_ai_support_session::{Helper, HelperVoice, RemoteSupportSessionPhase};
use cyrano_theme::{Portrait, SECONDARY_TEXT, TEXT, Typeface};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{Galley, Painter, Rect, pos2, vec2};

use crate::panel::badge::Badge;
use crate::panel::heading::Heading;
use crate::panel::icon::Icon;
use crate::panel::panel_painter::PanelPainter;
use crate::panel::remote_support_session::paint_helper_call_panel::PORTRAIT_GAP;
use crate::panel::remote_support_session::paint_voice_meter::{
    VOICE_METER_HEIGHT, VOICE_METER_WIDTH, paint_voice_meter,
};
use crate::text::RemoteSupportSessionText;
use crate::theme::PANEL_WIDTH;

/// The connected window is smaller than the others: it stays on the screen
/// for the whole remote support session, so it is as compact as possible,
/// the narrowest that holds its two pills in one row in every language. The
/// widest is Spanish's, "Micrófono encendido" and "Terminar", 414.2 points.
const CONNECTED_WIDTH: f32 = 415.0;
const CONNECTED_PADDING: f32 = 14.0;
/// The helper's name, beside their voice.
const NAME_SIZE: f32 = 24.0;
/// Between the name's line and "sees your screen and hears you".
const LINE_GAP: f32 = 2.0;
/// A level this loud fills the voice meter: libwebrtc's audio level of loud
/// speech.
const LOUD_HELPER_LEVEL: f32 = 0.3;
/// The helper's muted microphone, which takes the voice meter's place.
const MICROPHONE_OFF_SIZE: f32 = 24.0;
const SOUND_GAP: f32 = 12.0;
/// "Sees your screen and hears you", unless it needs smaller to fit.
const SEES_SCREEN_SIZE: f32 = 17.0;

/// The panel's width in `remote_support_session_phase`: the panel's usual
/// width, but for the connected window's, which shows as soon as the user
/// answers.
pub(crate) fn remote_support_session_width(remote_support_session_phase: RemoteSupportSessionPhase) -> f32 {
    match remote_support_session_phase {
        RemoteSupportSessionPhase::Connecting { .. } | RemoteSupportSessionPhase::Connected { .. } => CONNECTED_WIDTH,
        RemoteSupportSessionPhase::NotConnected | RemoteSupportSessionPhase::Ended => PANEL_WIDTH,
    }
}

/// The panel's padding in `remote_support_session_phase`: the connected panel's photo
/// takes more of the box.
pub(crate) fn remote_support_session_padding(remote_support_session_phase: RemoteSupportSessionPhase) -> f32 {
    match remote_support_session_phase {
        RemoteSupportSessionPhase::Connecting { .. } | RemoteSupportSessionPhase::Connected { .. } => CONNECTED_PADDING,
        RemoteSupportSessionPhase::NotConnected | RemoteSupportSessionPhase::Ended => 28.0,
    }
}

/// A remote support session with `helper`: their photo, as soon as the user
/// answers, as the canvas goes from the ringing straight to the connected
/// panel, and the screens that end it, each with the status disc of its
/// outcome. Its buttons are its pills.
pub(crate) fn paint_remote_support_session_panel(
    panel_painter: &mut PanelPainter<'_>,
    helper: &Helper,
    remote_support_session_phase: RemoteSupportSessionPhase,
) {
    let remote_support_session_text = panel_painter.user_interface_text().remote_support_session;
    let name = &helper.name;
    match remote_support_session_phase {
        // The helper is not heard before the two connect.
        RemoteSupportSessionPhase::Connecting { .. } => {
            let helper_voice = HelperVoice { microphone_on: true, level: 0.0 };
            paint_connected(panel_painter, helper, helper_voice, remote_support_session_text);
        }
        RemoteSupportSessionPhase::Connected { helper_voice, .. } => {
            paint_connected(panel_painter, helper, helper_voice, remote_support_session_text);
        }
        RemoteSupportSessionPhase::NotConnected => {
            let hint =
                RemoteSupportSessionText::with_name(remote_support_session_text.not_connected_hint_template, name);
            outcome(
                panel_painter,
                Badge::FailureIcon(Icon::Cross),
                remote_support_session_text.not_connected_title,
                &hint,
            );
        }
        RemoteSupportSessionPhase::Ended => {
            let hint = RemoteSupportSessionText::with_name(remote_support_session_text.ended_hint_template, name);
            outcome(panel_painter, Badge::MutedIcon(Icon::HandsetDown), remote_support_session_text.ended_title, &hint);
        }
    }
}

/// Whether `remote_support_session_phase` animates: the helper's voice
/// meter eases towards each level while their microphone is on.
pub(crate) fn remote_support_session_animates(remote_support_session_phase: RemoteSupportSessionPhase) -> bool {
    match remote_support_session_phase {
        RemoteSupportSessionPhase::Connected { helper_voice, .. } => helper_voice.microphone_on,
        RemoteSupportSessionPhase::Connecting { .. }
        | RemoteSupportSessionPhase::NotConnected
        | RemoteSupportSessionPhase::Ended => false,
    }
}

/// The outcome's status disc beside its title and its secondary line.
fn outcome(panel_painter: &mut PanelPainter<'_>, badge: Badge, title: &str, hint: &str) {
    Heading { badge: Some(badge), title, detail: Some(hint), line_gap: 4.0, inset: 0.0, max_lines: None }
        .paint(panel_painter);
}

/// The helper's photo, or initial, beside their name, their voice meter or
/// their muted microphone, and "sees your screen and hears you" on one line.
fn paint_connected(
    panel_painter: &mut PanelPainter<'_>,
    helper: &Helper,
    helper_voice: HelperVoice,
    remote_support_session_text: &RemoteSupportSessionText,
) {
    let painter = panel_painter.painter().clone();
    let top = panel_painter.top();
    let portrait_rect =
        Rect::from_min_size(pos2(panel_painter.left(), top), vec2(Portrait::WINDOW_SIZE, Portrait::WINDOW_SIZE));
    Portrait {
        name: &helper.name,
        photo: helper.photo.as_deref(),
        rect: portrait_rect,
        initial_size: Portrait::WINDOW_INITIAL_SIZE,
    }
    .paint(&painter);
    let text_left = portrait_rect.right() + PORTRAIT_GAP;
    let text_width = panel_painter.content_width() - Portrait::WINDOW_SIZE - PORTRAIT_GAP;
    let sound_width = if helper_voice.microphone_on { VOICE_METER_WIDTH } else { MICROPHONE_OFF_SIZE };
    // One line, cut short, as in the settings window's rows: the panel keeps
    // its height.
    let mut name_layout_job =
        LayoutJob::single_section(helper.name.clone(), TextFormat::simple(Typeface::bold(NAME_SIZE), TEXT));
    name_layout_job.wrap = TextWrapping::truncate_at_width(text_width - SOUND_GAP - sound_width);
    let name_galley = painter.layout_job(name_layout_job);
    let sees_screen_galley = one_line(&painter, remote_support_session_text.sees_screen, text_width);
    // The name's line is as tall as the voice meter's box, at least.
    let name_line_height = name_galley.size().y.max(VOICE_METER_HEIGHT);
    let column_height = name_line_height + LINE_GAP + sees_screen_galley.size().y;
    let name_line_top = portrait_rect.center().y - column_height / 2.0;
    let name_size = name_galley.size();
    let name_centre_y = name_line_top + name_line_height / 2.0;
    painter.galley(pos2(text_left, name_centre_y - name_size.y / 2.0), name_galley, TEXT);
    let sound_left_centre = pos2(text_left + name_size.x + SOUND_GAP, name_centre_y);
    if helper_voice.microphone_on {
        let loudness = (helper_voice.level / LOUD_HELPER_LEVEL).clamp(0.0, 1.0);
        paint_voice_meter(&painter, panel_painter.context(), sound_left_centre, loudness);
    } else {
        let centre = sound_left_centre + vec2(MICROPHONE_OFF_SIZE / 2.0, 0.0);
        Icon::MicrophoneOff.paint(&painter, centre, MICROPHONE_OFF_SIZE, SECONDARY_TEXT);
    }
    painter.galley(pos2(text_left, name_line_top + name_line_height + LINE_GAP), sees_screen_galley, SECONDARY_TEXT);
    panel_painter.advance(Portrait::WINDOW_SIZE);
}

/// `text` on one line within `width`: in the panel's secondary size, or
/// smaller where a language's words are longer.
fn one_line(painter: &Painter, text: &str, width: f32) -> Arc<Galley> {
    let galley = painter.layout_no_wrap(text.to_string(), Typeface::regular(SEES_SCREEN_SIZE), SECONDARY_TEXT);
    if galley.size().x <= width {
        return galley;
    }
    let fitting_size = (SEES_SCREEN_SIZE * width / galley.size().x).floor();
    painter.layout_no_wrap(text.to_string(), Typeface::regular(fitting_size), SECONDARY_TEXT)
}
