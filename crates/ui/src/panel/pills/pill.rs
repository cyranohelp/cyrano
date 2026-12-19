use std::borrow::Cow;
use std::f32::consts::TAU;

use cyrano_ai_support_session::Command;
use cyrano_theme::{INK, OUTLINE, RAISED, RED, SECONDARY_TEXT, TEXT, Typeface, YELLOW};
use eframe::egui::{CornerRadius, CursorIcon, Id, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::panel::icon::Icon;
use crate::text::UserInterfaceText;
use crate::theme::{PILL_GAP, PILL_HEIGHT, PILLS_BAND};

// Every pill has the design system's one size, the connected remote support
// session's too, though its window is smaller, so that the pills look the
// same in every window.
const LABEL_SIZE: f32 = 20.0;
const ICON_SIZE: f32 = 22.0;
const PADDING_BEFORE_ICON: f32 = 14.0;
const PADDING_AFTER_LABEL: f32 = 18.0;
const ICON_GAP: f32 = 8.0;
const OUTLINE_WIDTH: f32 = 2.0;
/// One pulse of the sound waves while the voice reads, in seconds. The outer
/// wave follows the inner one a quarter of a pulse later.
const PULSE: f32 = 1.0;

/// One of the small buttons outside the panel's box, which carry
/// the actions on the window itself. In a row the main one is last.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Pill {
    /// A round button with the speaker alone, without a label: the voice is
    /// secondary, and with a label three pills did not fit in one row of the
    /// panel in every language.
    Repeat,
    /// Where "Repeat" is while the voice reads, as round: a status, not a
    /// button, in grey, with pulsing sound waves.
    Reading,
    Cancel,
    Close,
    /// Tries again: listens again, or looks again.
    Retry,
    /// Ends the remote support session: outlined in red, like a call's end.
    End,
    /// Shows the microphone on during a remote support session, in yellow,
    /// and turns it off.
    MicrophoneOn,
    /// Shows it off, in grey, and turns it on.
    MicrophoneOff,
    /// Declines a helper call: outlined in red, like a call's end.
    Decline,
    Answer,
    /// Leaves the update that the panel offers for later.
    PostponeUpdate,
    /// Installs the update that the panel offers.
    InstallUpdate,
}

impl Pill {
    /// Paints `pills` side by side at the right end of `band`, and returns
    /// the command of the one clicked.
    pub(crate) fn paint_row(
        ui: &mut Ui,
        pills: &[Pill],
        band: Rect,
        time: f64,
        user_interface_text: &UserInterfaceText,
    ) -> Option<Command> {
        let pill_rects = Pill::row_rects(ui.painter(), pills, band, user_interface_text);
        let mut command = None;
        for (pill, pill_rect) in pills.iter().zip(pill_rects) {
            if let Some(clicked_command) = pill.paint(ui, pill_rect, time, user_interface_text) {
                command = Some(clicked_command);
            }
        }
        command
    }

    /// Where `pills` go, in their order: side by side at the right end of
    /// `band`'s first row, the main one last, and those that do not fit
    /// there at the right end of the next row, under it. Each is rounded by
    /// half its height.
    pub(crate) fn row_rects(
        painter: &Painter,
        pills: &[Pill],
        band: Rect,
        user_interface_text: &UserInterfaceText,
    ) -> Vec<Rect> {
        let mut right = band.max.x;
        let mut top = band.min.y;
        let mut pill_rects: Vec<Rect> = pills
            .iter()
            .rev()
            .map(|pill| {
                let width = pill.width(painter, user_interface_text);
                // The first pill of a row stays in it, however wide.
                if right - width < band.min.x && right < band.max.x {
                    right = band.max.x;
                    top += PILLS_BAND;
                }
                let pill_rect = Rect::from_min_max(pos2(right - width, top), pos2(right, top + PILL_HEIGHT));
                right -= width + PILL_GAP;
                pill_rect
            })
            .collect();
        pill_rects.reverse();
        pill_rects
    }

    /// How many rows `pills` take in a band `band_width` wide: one when they
    /// fit side by side, as the canvas draws them, and none without pills.
    pub(crate) fn row_count(
        painter: &Painter,
        pills: &[Pill],
        band_width: f32,
        user_interface_text: &UserInterfaceText,
    ) -> u32 {
        let band = Rect::from_min_size(Pos2::ZERO, vec2(band_width, PILLS_BAND));
        let pill_rects = Pill::row_rects(painter, pills, band, user_interface_text);
        pill_rects.iter().map(|pill_rect| (pill_rect.min.y / PILLS_BAND).round() as u32 + 1).max().unwrap_or(0)
    }

    /// What the pill says beside its icon: nothing for the round ones.
    fn label(&self, user_interface_text: &UserInterfaceText) -> Option<Cow<'static, str>> {
        let remote_support_session_text = user_interface_text.remote_support_session;
        match self {
            Pill::Repeat | Pill::Reading => None,
            Pill::Cancel => Some(user_interface_text.cancel.into()),
            Pill::Close => Some(user_interface_text.close.into()),
            Pill::Retry => Some(user_interface_text.retry.into()),
            Pill::End => Some(remote_support_session_text.end.into()),
            Pill::MicrophoneOn => Some(remote_support_session_text.microphone_on.into()),
            Pill::MicrophoneOff => Some(remote_support_session_text.microphone_off.into()),
            Pill::Decline => Some(remote_support_session_text.decline.into()),
            Pill::Answer => Some(remote_support_session_text.answer.into()),
            Pill::PostponeUpdate => Some(user_interface_text.postpone_update.into()),
            Pill::InstallUpdate => Some(user_interface_text.install_update.into()),
        }
    }

    /// What clicking it sends: nothing for a status.
    fn command(&self) -> Option<Command> {
        match self {
            Pill::Repeat => Some(Command::Repeat),
            Pill::Reading => None,
            Pill::Cancel => Some(Command::Cancel),
            Pill::Close => Some(Command::Close),
            Pill::Retry => Some(Command::Retry),
            Pill::End => Some(Command::EndRemoteSupportSession),
            Pill::MicrophoneOn => Some(Command::SetMicrophoneOn(false)),
            Pill::MicrophoneOff => Some(Command::SetMicrophoneOn(true)),
            Pill::Decline => Some(Command::DeclineHelperCall),
            Pill::Answer => Some(Command::AnswerHelperCall),
            Pill::PostponeUpdate => Some(Command::PostponeUpdate),
            Pill::InstallUpdate => Some(Command::InstallUpdate),
        }
    }

    /// A round pill is as wide as it is high.
    fn width(&self, painter: &Painter, user_interface_text: &UserInterfaceText) -> f32 {
        match self.label(user_interface_text) {
            Some(label) => {
                let label_width = painter.layout_no_wrap(label.into_owned(), Typeface::bold(LABEL_SIZE), TEXT).size().x;
                PADDING_BEFORE_ICON + ICON_SIZE + ICON_GAP + label_width + PADDING_AFTER_LABEL
            }
            None => PILL_HEIGHT,
        }
    }

    /// Paints the pill in `rect`, and returns its command when it was
    /// clicked.
    fn paint(&self, ui: &mut Ui, rect: Rect, time: f64, user_interface_text: &UserInterfaceText) -> Option<Command> {
        let (hovered, clicked_command) = match self.command() {
            Some(command) => {
                let response = ui
                    .interact(rect, Id::unique(("panel-pill", self)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                (response.hovered(), response.clicked().then_some(command))
            }
            None => (false, None),
        };
        let painter = ui.painter();
        // Under the pointer, the raised fill, as every control that reacts.
        let fill = if hovered { RAISED } else { INK };
        let (outline, label_colour) = match self {
            Pill::Reading | Pill::MicrophoneOff => (Stroke::new(OUTLINE_WIDTH, OUTLINE), SECONDARY_TEXT),
            Pill::End | Pill::Decline => (Stroke::new(OUTLINE_WIDTH, RED), TEXT),
            Pill::Repeat
            | Pill::Cancel
            | Pill::Close
            | Pill::Retry
            | Pill::MicrophoneOn
            | Pill::Answer
            | Pill::PostponeUpdate
            | Pill::InstallUpdate => (Stroke::new(OUTLINE_WIDTH, YELLOW), TEXT),
        };
        painter.rect(rect, CornerRadius::same((PILL_HEIGHT / 2.0) as u8), fill, outline, StrokeKind::Inside);
        match self.label(user_interface_text) {
            Some(label) => {
                let icon_centre = pos2(rect.min.x + PADDING_BEFORE_ICON + ICON_SIZE / 2.0, rect.center().y);
                self.paint_icon(painter, icon_centre, time);
                let label_galley = painter.layout_no_wrap(label.into_owned(), Typeface::bold(LABEL_SIZE), label_colour);
                let label_top = rect.center().y - label_galley.size().y / 2.0;
                let label_left = icon_centre.x + ICON_SIZE / 2.0 + ICON_GAP;
                painter.galley(pos2(label_left, label_top), label_galley, label_colour);
            }
            None => self.paint_icon(painter, rect.center(), time),
        }
        clicked_command
    }

    fn paint_icon(&self, painter: &Painter, centre: Pos2, time: f64) {
        match self {
            Pill::Repeat => {
                Icon::SpeakerCone.paint(painter, centre, ICON_SIZE, YELLOW);
                Icon::InnerSoundWave.paint(painter, centre, ICON_SIZE, YELLOW);
            }
            // A status, in grey.
            Pill::Reading => {
                Icon::SpeakerCone.paint(painter, centre, ICON_SIZE, SECONDARY_TEXT);
                let inner_colour = SECONDARY_TEXT.gamma_multiply(pulse(time, 0.0));
                Icon::InnerSoundWave.paint(painter, centre, ICON_SIZE, inner_colour);
                let outer_colour = SECONDARY_TEXT.gamma_multiply(pulse(time, PULSE / 4.0));
                Icon::OuterSoundWave.paint(painter, centre, ICON_SIZE, outer_colour);
            }
            Pill::Cancel | Pill::Close => Icon::Cross.paint(painter, centre, ICON_SIZE, YELLOW),
            Pill::Retry => Icon::Retry.paint(painter, centre, ICON_SIZE, YELLOW),
            Pill::End => Icon::HandsetDown.paint(painter, centre, ICON_SIZE, RED),
            // The microphone as it is.
            Pill::MicrophoneOn => Icon::Microphone.paint(painter, centre, ICON_SIZE, YELLOW),
            Pill::MicrophoneOff => Icon::MicrophoneOff.paint(painter, centre, ICON_SIZE, SECONDARY_TEXT),
            Pill::Decline => Icon::DeclineHandset.paint(painter, centre, ICON_SIZE, RED),
            Pill::Answer => Icon::AnswerHandset.paint(painter, centre, ICON_SIZE, YELLOW),
            Pill::PostponeUpdate => Icon::Clock.paint(painter, centre, ICON_SIZE, YELLOW),
            Pill::InstallUpdate => Icon::Download.paint(painter, centre, ICON_SIZE, YELLOW),
        }
    }
}

/// A sound wave's opacity at `time`, `delay` seconds behind the first: from
/// faint to full and back, softly.
fn pulse(time: f64, delay: f32) -> f32 {
    // Wraps every hour, so that the seconds stay precise as f32.
    let time = (time % 3600.0) as f32 - delay;
    0.25 + 0.75 * (0.5 - 0.5 * (TAU * time / PULSE).cos())
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{Helper, HelperVoice, Language, Phase, RemoteSupportSessionPhase};
    use eframe::egui::{Context, RawInput};

    use super::*;
    use crate::panel::panel_width;
    use crate::theme::PANEL_WIDTH;

    /// The rects of `pills` in the band of a panel `band_width` wide, laid
    /// out with the user interface's typeface in `language`.
    fn pill_rects_in_band(pills: &[Pill], band_width: f32, language: Language) -> (Rect, Vec<Rect>) {
        let context = Context::default();
        Typeface::install(&context);
        let band = Rect::from_min_size(pos2(100.0, 500.0), vec2(band_width, PILLS_BAND - PILL_GAP));
        let mut pill_rects = Vec::new();
        context
            .run_ui(RawInput::default(), |ui| {
                pill_rects = Pill::row_rects(ui.painter(), pills, band, UserInterfaceText::of(language));
            })
            .drop_without_applying_deltas();
        (band, pill_rects)
    }

    /// The languages in which `pills` take more than one row in a band
    /// `band_width` wide.
    fn languages_with_two_rows(pills: &[Pill], band_width: f32) -> Vec<Language> {
        Language::ALL
            .into_iter()
            .filter(|language| {
                let (band, pill_rects) = pill_rects_in_band(pills, band_width, *language);
                pill_rects.iter().any(|pill_rect| pill_rect.min.y != band.min.y)
            })
            .collect()
    }

    #[test]
    fn pills_too_wide_for_one_row_go_on_to_a_second_row_inside_the_band() {
        // Exercise
        // Each pill fits alone in a band this wide, but not the two.
        let (band, pill_rects) = pill_rects_in_band(&[Pill::Decline, Pill::Answer], 200.0, Language::German);

        // Verify
        let rows: Vec<f32> = pill_rects.iter().map(|pill_rect| pill_rect.min.y).collect();
        assert_eq!(rows, vec![band.min.y + PILLS_BAND, band.min.y]);
        assert!(pill_rects.iter().all(|pill_rect| pill_rect.min.x >= band.min.x && pill_rect.max.x <= band.max.x));
    }

    #[test]
    fn pills_that_fit_side_by_side_keep_one_row() {
        // Exercise
        let (band, pill_rects) = pill_rects_in_band(&[Pill::Repeat, Pill::Close], PANEL_WIDTH, Language::Italian);

        // Verify
        assert!(pill_rects.iter().all(|pill_rect| pill_rect.min.y == band.min.y));
    }

    #[test]
    fn the_repeat_and_reading_pills_are_round() {
        // Exercise
        let (_, pill_rects) = pill_rects_in_band(&[Pill::Repeat, Pill::Reading], PANEL_WIDTH, Language::English);

        // Verify
        assert!(pill_rects.iter().all(|pill_rect| pill_rect.width() == pill_rect.height()), "{pill_rects:?}");
    }

    #[test]
    fn a_connected_remote_support_session_s_pills_fit_in_one_row_of_its_window_in_every_language() {
        // Setup SUT
        let connected_width = panel_width(&Phase::RemoteSupportSession {
            helper: Helper { id: "paolo-id".to_string(), name: "Paolo".to_string(), photo: None },
            remote_support_session_phase: RemoteSupportSessionPhase::Connected {
                pointer: None,
                microphone_on: true,
                helper_voice: HelperVoice { microphone_on: true, level: 0.0 },
            },
        });

        // Exercise
        let languages_with_two_rows: Vec<(Language, Pill)> = [Pill::MicrophoneOn, Pill::MicrophoneOff]
            .into_iter()
            .flat_map(|microphone_pill| {
                languages_with_two_rows(&[microphone_pill.clone(), Pill::End], connected_width)
                    .into_iter()
                    .map(move |language| (language, microphone_pill.clone()))
            })
            .collect();

        // Verify
        assert_eq!(languages_with_two_rows, Vec::<(Language, Pill)>::new());
    }

    #[test]
    fn a_helper_call_s_pills_fit_in_one_row_of_a_panel_in_every_language() {
        // Exercise
        let languages_with_two_rows = languages_with_two_rows(&[Pill::Decline, Pill::Answer], PANEL_WIDTH);

        // Verify
        assert_eq!(languages_with_two_rows, Vec::<Language>::new());
    }
}
