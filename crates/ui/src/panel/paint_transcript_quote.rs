use cyrano_theme::{TEXT, YELLOW};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{Color32, Id, Rect, pos2, vec2};

use crate::panel::panel_painter::PanelPainter;
use crate::theme::TEXT_SIZE;
use cyrano_theme::Typeface;

pub(crate) const TRANSCRIPT_LINE_HEIGHT: f32 = 32.0;
/// The marks are those of the looking panel's quote, which takes this one's
/// place when the user has finished: as large, as far from the text, and as
/// far above their line's top.
const QUOTE_MARK_SIZE: f32 = 40.0;
const QUOTE_MARK_GAP: f32 = 8.0;
const QUOTE_MARK_RISE: f32 = 4.0;
/// The most lines shown: once the transcript needs more, its first lines
/// leave.
const TRANSCRIPT_LINES: usize = 8;
/// How fast the characters are written out, at least: as smooth text
/// streaming does, at an even pace.
const CHARACTERS_PER_SECOND: f32 = 20.0;
/// The most a newly heard text lags behind before it is written faster.
const CATCH_UP_SECONDS: f32 = 1.0;

/// How much of the transcript is written out, which the panel keeps between
/// frames.
#[derive(Clone, Copy, Default)]
struct WrittenOut {
    characters: f32,
    time: f64,
}

/// What the desktop app hears, written out as the user speaks: one character at a
/// time at an even pace, on as many lines as it needs. The opening quotation
/// mark is at the left edge, level with the first line, and the closing one
/// at the right edge, level with the last line, wherever the text ends.
///
/// Nothing of it shows below `visible_bottom`: the box grows to a new line
/// over a moment, and uncovers the line as it does.
pub(crate) fn paint_transcript_quote(
    panel_painter: &mut PanelPainter<'_>,
    transcript: &str,
    time: f64,
    visible_bottom: f32,
) {
    let written_out_characters = written_out_characters(panel_painter, transcript, time);
    let top = panel_painter.top();
    let left = panel_painter.left();
    let width = panel_painter.content_width();
    let opening_mark = panel_painter.layout("“", Typeface::bold(QUOTE_MARK_SIZE), YELLOW, f32::INFINITY);
    let closing_mark = panel_painter.layout("”", Typeface::bold(QUOTE_MARK_SIZE), YELLOW, f32::INFINITY);
    let mark_width = opening_mark.size().x.max(closing_mark.size().x);
    let text_left = left + mark_width + QUOTE_MARK_GAP;
    let text_width = width - 2.0 * (mark_width + QUOTE_MARK_GAP);
    let text_galley =
        panel_painter.painter().layout_job(transcript_layout_job(transcript, written_out_characters, text_width));
    let line_characters: Vec<usize> = text_galley.rows.iter().map(|placed_row| placed_row.row.glyphs.len()).collect();
    let written_out_lines = written_out_lines(&line_characters, written_out_characters);
    let shown_lines = written_out_lines.min(TRANSCRIPT_LINES);
    let left_lines = written_out_lines - shown_lines;
    let shown_height = shown_lines as f32 * TRANSCRIPT_LINE_HEIGHT;
    let closing_mark_left = left + width - closing_mark.size().x;
    let last_line_top = top + shown_height - TRANSCRIPT_LINE_HEIGHT;
    let painter = panel_painter.painter().with_clip_rect(Rect::from_min_max(
        pos2(left, top - TRANSCRIPT_LINE_HEIGHT),
        pos2(left + width, visible_bottom),
    ));
    painter.galley(pos2(left, top - QUOTE_MARK_RISE), opening_mark, YELLOW);
    // The lines that left are above the clip.
    let text_painter =
        painter.with_clip_rect(Rect::from_min_size(pos2(text_left, top), vec2(text_width, shown_height)));
    text_painter.galley(pos2(text_left, top - left_lines as f32 * TRANSCRIPT_LINE_HEIGHT), text_galley, TEXT);
    painter.galley(pos2(closing_mark_left, last_line_top - QUOTE_MARK_RISE), closing_mark, YELLOW);
    panel_painter.advance(shown_height);
}

/// The whole transcript wrapped at `wrap_width`, of which only the first
/// `written_out_characters` show. Laying out what is still to be written
/// keeps every word on its line while it is written out: a word wrapped
/// only once it grew too long would jump to the next line halfway.
fn transcript_layout_job(transcript: &str, written_out_characters: usize, wrap_width: f32) -> LayoutJob {
    let written_out_bytes = transcript
        .char_indices()
        .nth(written_out_characters)
        .map_or(transcript.len(), |(byte_index, _character)| byte_index);
    let (written_out_text, unwritten_text) = transcript.split_at(written_out_bytes);
    let text_format = |colour: Color32| TextFormat {
        font_id: Typeface::regular(TEXT_SIZE),
        color: colour,
        line_height: Some(TRANSCRIPT_LINE_HEIGHT),
        ..TextFormat::default()
    };
    let mut layout_job = LayoutJob::default();
    layout_job.append(written_out_text, 0.0, text_format(TEXT));
    layout_job.append(unwritten_text, 0.0, text_format(Color32::TRANSPARENT));
    layout_job.wrap = TextWrapping { max_width: wrap_width, ..TextWrapping::default() };
    layout_job
}

/// How many lines hold the first `written_out_characters`, of a text whose
/// lines have `line_characters` each. The first line counts even when empty,
/// and a line counts from its first written-out character.
fn written_out_lines(line_characters: &[usize], written_out_characters: usize) -> usize {
    let mut characters = 0;
    for (line_index, characters_of_line) in line_characters.iter().enumerate() {
        characters += characters_of_line;
        if characters >= written_out_characters {
            return line_index + 1;
        }
    }
    line_characters.len().max(1)
}

/// How many characters of `transcript` are written out by `time`. They
/// follow it at an even pace, faster when it runs ahead, and never past its
/// end, which a revised transcript may move back.
fn written_out_characters(panel_painter: &PanelPainter<'_>, transcript: &str, time: f64) -> usize {
    let id = Id::unique("transcript_written_out");
    let transcript_characters = transcript.chars().count() as f32;
    let written_out = panel_painter.context().data_mut(|data| {
        let written_out = data.get_temp_mut_or_default::<WrittenOut>(id);
        let elapsed = if written_out.time == 0.0 { 0.0 } else { (time - written_out.time).max(0.0) as f32 };
        let lag = (transcript_characters - written_out.characters).max(0.0);
        let speed = CHARACTERS_PER_SECOND.max(lag / CATCH_UP_SECONDS);
        written_out.characters = (written_out.characters + speed * elapsed).min(transcript_characters);
        written_out.time = time;
        *written_out
    });
    written_out.characters.floor() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_written_out_still_takes_the_first_line() {
        // Exercise
        let lines = written_out_lines(&[0], 0);

        // Verify
        assert_eq!(lines, 1);
    }

    #[test]
    fn a_line_written_out_to_its_end_does_not_yet_take_the_next_line() {
        // Exercise
        let lines = written_out_lines(&[20, 15], 20);

        // Verify
        assert_eq!(lines, 1);
    }

    #[test]
    fn the_first_character_of_a_line_takes_that_line() {
        // Exercise
        let lines = written_out_lines(&[20, 15, 8], 21);

        // Verify
        assert_eq!(lines, 2);
    }

    #[test]
    fn a_transcript_written_out_whole_takes_all_its_lines() {
        // Exercise
        let lines = written_out_lines(&[20, 15, 8], 43);

        // Verify
        assert_eq!(lines, 3);
    }
}
