use cyrano_theme::{SECONDARY_TEXT, Typeface};
use eframe::egui::Painter;

use crate::panel::indication::paint_paging_row::PAGING_ROW_HEIGHT;
use crate::panel::panel_painter::panel_layout_job;
use crate::theme::TEXT_SIZE;

/// The sentences' ends: a page ends after one when it can.
const SENTENCE_ENDS: [char; 4] = ['.', '!', '?', '…'];

/// An indication's detail cut into the pages that the panel shows.
#[derive(Debug, PartialEq)]
pub(crate) struct DetailPages {
    pub(crate) pages: Vec<String>,
    /// The most lines that a page takes: every page keeps that height, so
    /// that the panel neither moves nor resizes as its pages turn.
    pub(crate) page_lines: usize,
}

/// `detail` cut into pages that each fit in `room` points of height, laid
/// out `text_width` wide: the whole detail on one page when it fits, else
/// pages of as many whole lines as fit above the paging row, each ending at
/// the last sentence's end within its lines, as the canvas's long answer
/// does, or at its last line when a sentence runs past it.
pub(crate) fn detail_pages(painter: &Painter, detail: &str, text_width: f32, room: f32) -> DetailPages {
    let layout = |text: &str| {
        painter.layout_job(panel_layout_job(text, Typeface::regular(TEXT_SIZE), SECONDARY_TEXT, text_width))
    };
    let detail_galley = layout(detail);
    if detail_galley.size().y <= room {
        return DetailPages { pages: vec![detail.to_string()], page_lines: detail_galley.rows.len() };
    }
    // At least a line on a page, however short the room: a page of none
    // would never end the detail.
    let lines_per_page = ((room - PAGING_ROW_HEIGHT) / Typeface::line_height(TEXT_SIZE)).floor().max(1.0) as usize;
    let mut pages = Vec::new();
    let mut rest = detail.trim().to_string();
    loop {
        let rest_galley = layout(&rest);
        if rest_galley.rows.len() <= lines_per_page {
            pages.push(rest);
            break;
        }
        let characters_in_lines: usize = rest_galley.rows[..lines_per_page]
            .iter()
            .map(|placed_row| placed_row.char_count_including_newline().0)
            .sum();
        let (page, next_rest) = split_at_sentence_end(&rest, characters_in_lines);
        pages.push(page);
        rest = next_rest;
    }
    let page_lines = pages.iter().map(|page| layout(page).rows.len()).max().unwrap_or(0);
    DetailPages { pages, page_lines }
}

/// `text` cut within its first `character_count` characters, fewer than it
/// has, after the last sentence's end there, or after them all when there is
/// none; both halves trimmed.
fn split_at_sentence_end(text: &str, character_count: usize) -> (String, String) {
    let characters: Vec<char> = text.chars().collect();
    let sentence_end = (1..character_count)
        .rev()
        .find(|&index| SENTENCE_ENDS.contains(&characters[index - 1]) && characters[index].is_whitespace());
    let cut = sentence_end.unwrap_or(character_count);
    let page: String = characters[..cut].iter().collect();
    let rest: String = characters[cut..].iter().collect();
    (page.trim().to_string(), rest.trim().to_string())
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, RawInput};

    use super::*;

    #[test]
    fn a_detail_that_fits_is_one_page() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);

        // Exercise
        let mut detail_pages_found = None;
        context
            .run_ui(RawInput::default(), |ui| {
                detail_pages_found =
                    Some(detail_pages(ui.painter(), "Il pulsante per stampare è in alto.", 400.0, 200.0));
            })
            .drop_without_applying_deltas();

        // Verify
        assert_eq!(
            detail_pages_found.map(|detail_pages| detail_pages.pages),
            Some(vec!["Il pulsante per stampare è in alto.".to_string()])
        );
    }

    #[test]
    fn a_detail_too_long_for_its_room_is_cut_into_pages_that_keep_every_word() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);

        // Exercise
        let detail = "Alle 19:30 al più tardi, presentando la tessera sanitaria della persona a cui è intestata \
                      la ricetta. Se ci va qualcun altro al posto tuo, deve portare una delega firmata da te e una \
                      copia del tuo documento d'identità. Se non ritiri entro quella data, la prenotazione si \
                      annulla da sola.";
        let mut pages = Vec::new();
        context
            .run_ui(RawInput::default(), |ui| {
                pages = detail_pages(ui.painter(), detail, 400.0, 200.0).pages;
            })
            .drop_without_applying_deltas();

        // Verify
        let words: Vec<&str> = pages.iter().flat_map(|page| page.split_whitespace()).collect();
        assert!(pages.len() > 1 && words == detail.split_whitespace().collect::<Vec<_>>(), "{pages:?}");
    }

    #[test]
    fn a_page_ends_at_the_last_sentence_end_within_its_lines() {
        // Exercise
        let (page, rest) = split_at_sentence_end("Prima frase. Seconda frase lunga. Terza", 30);

        // Verify
        assert_eq!((page.as_str(), rest.as_str()), ("Prima frase.", "Seconda frase lunga. Terza"));
    }

    #[test]
    fn a_page_without_a_sentence_end_within_its_lines_ends_at_its_last_line() {
        // Exercise
        let (page, rest) = split_at_sentence_end("Una frase molto lunga senza fine", 10);

        // Verify
        assert_eq!((page.as_str(), rest.as_str()), ("Una frase", "molto lunga senza fine"));
    }
}
