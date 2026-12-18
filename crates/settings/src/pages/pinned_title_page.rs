use cyrano_theme::{INK, TEXT, Typeface};
use eframe::egui::scroll_area::ScrollAreaOutput;
use eframe::egui::style::ScrollFadeStyle;
use eframe::egui::{Frame, Margin, RichText, ScrollArea, Ui, UiBuilder};

use crate::settings_theme::{PAGE_MARGIN, PAGE_VERTICAL_MARGIN, TITLE_SIZE};

/// The scroll bar floats in this much of the page's right margin, beside
/// the fields.
pub(crate) const SCROLL_BAR_GUTTER: i8 = PAGE_MARGIN / 2;
/// Between the title's line and the area that scrolls under it.
const TITLE_GAP: f32 = 20.0;
/// The fades at the scrolling area's top edge, under the title, and its
/// bottom edge, from the window's background to the fields. Each shows only
/// while fields pass that edge, and grows to its full strength over the
/// first this many points that they scroll past it: at rest, the top one is
/// not there, and nothing covers a field.
const FADE_HEIGHT: f32 = 24.0;

/// A page whose `title` stays at the top of `ui` while `add_contents`, under
/// it, scrolls beneath it when taller than the space left, and only then.
/// The area that scrolls fills the rest of `ui`, so it ends where `ui` does.
pub(crate) fn pinned_title_page<R>(
    ui: &mut Ui,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> ScrollAreaOutput<R> {
    let title_rect = ui.label(RichText::new(title).font(Typeface::bold(TITLE_SIZE)).color(TEXT)).rect;
    let mut scrolling_rect = ui.max_rect();
    scrolling_rect.set_top(title_rect.bottom() + TITLE_GAP);
    ui.scope_builder(UiBuilder::new().max_rect(scrolling_rect), |ui| {
        // The fields keep the page's spacing, and their own scroll areas,
        // such as the memory's box, the style's fades: the page's are for
        // its own edges only.
        let page_spacing = ui.spacing().clone();
        let scrolling_spacing = ui.spacing_mut();
        scrolling_spacing.scroll.fade = ScrollFadeStyle { strength: 1.0, size: FADE_HEIGHT };
        // How far from an edge egui stops a field that it scrolls into view,
        // as a text field does with its cursor: clear of the fade.
        scrolling_spacing.item_spacing.y = FADE_HEIGHT;
        // Filled with the window's background, which its frame paints under
        // the page, because egui fades a scroll area into the fill of the
        // frames around it, and none would be transparent.
        Frame::new()
            .fill(INK)
            .show(ui, |ui| {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    *ui.spacing_mut() = page_spacing;
                    Frame::new()
                        .inner_margin(Margin { right: SCROLL_BAR_GUTTER, bottom: PAGE_VERTICAL_MARGIN, ..Margin::ZERO })
                        .show(ui, add_contents)
                        .inner
                })
            })
            .inner
    })
    .inner
}

#[cfg(test)]
mod tests {
    use eframe::egui::style::ScrollAnimation;
    use eframe::egui::{Context, FullOutput, Pos2, RawInput, Rect, Sense, Shape, pos2, vec2};

    use super::*;
    use crate::settings_style::settings_style;

    /// The page area of the settings window, under its top margin and above
    /// its save bar, without the margins at its sides.
    const PAGE_RECT: Rect = Rect::from_min_max(pos2(288.0, 32.0), pos2(900.0, 616.0));

    /// A context with the window's style and typefaces.
    fn settings_context() -> Context {
        let context = Context::default();
        Typeface::install(&context);
        context.set_global_style(settings_style());
        context
    }

    /// Draws, in `PAGE_RECT` on `context`, a page titled `title` with
    /// `add_contents`. Returns the frame's output and the scroll area's.
    fn draw_page_with(
        context: &Context,
        title: &str,
        mut add_contents: impl FnMut(&mut Ui) -> Rect,
    ) -> (FullOutput, ScrollAreaOutput<Rect>) {
        let mut scroll_area_output = None;
        let raw_input =
            RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(920.0, 700.0))), ..RawInput::default() };
        let mut full_output = context.run_ui(raw_input, |ui| {
            scroll_area_output = Some(
                ui.scope_builder(UiBuilder::new().max_rect(PAGE_RECT), |ui| {
                    pinned_title_page(ui, title, &mut add_contents)
                })
                .inner,
            );
        });
        full_output.textures_delta.clear();
        (full_output, scroll_area_output.unwrap())
    }

    /// Draws a page titled `title` whose contents are a block
    /// `contents_height` tall, and scrolls its contents by `scroll_by` points
    /// down, which the next frame shows.
    fn draw_page(
        context: &Context,
        title: &str,
        contents_height: f32,
        scroll_by: f32,
    ) -> (FullOutput, ScrollAreaOutput<Rect>) {
        draw_page_with(context, title, |ui| {
            let (contents_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), contents_height), Sense::hover());
            ui.scroll_with_delta_animation(vec2(0.0, -scroll_by), ScrollAnimation::none());
            contents_rect
        })
    }

    /// Draws a page titled `title` whose contents are a line 20 points tall
    /// between two blocks 1000 points tall, scrolling the line into view if
    /// `scroll_to_line`. Returns the line's place and the scroll area's.
    fn draw_page_with_line(context: &Context, title: &str, scroll_to_line: bool) -> (Rect, Rect) {
        let (_, scroll_area_output) = draw_page_with(context, title, |ui| {
            ui.allocate_exact_size(vec2(ui.available_width(), 1000.0), Sense::hover());
            let (line_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
            ui.allocate_exact_size(vec2(ui.available_width(), 1000.0), Sense::hover());
            if scroll_to_line {
                ui.scroll_to_rect_animation(line_rect, None, ScrollAnimation::none());
            }
            line_rect
        });
        (scroll_area_output.inner, scroll_area_output.inner_rect)
    }

    /// Where the text `text` was painted, in `full_output`.
    fn text_position(full_output: &FullOutput, text: &str) -> Option<Pos2> {
        full_output.shapes.iter().find_map(|clipped_shape| {
            if let Shape::Text(text_shape) = &clipped_shape.shape
                && text_shape.galley.text() == text
            {
                Some(text_shape.pos)
            } else {
                None
            }
        })
    }

    /// The rectangles of the gradients that `full_output` paints: the
    /// fades, the only meshes of a page of blank contents.
    fn fades(full_output: &FullOutput) -> Vec<Rect> {
        full_output
            .shapes
            .iter()
            .filter_map(
                |clipped_shape| {
                    if let Shape::Mesh(mesh) = &clipped_shape.shape { Some(mesh.calc_bounds()) } else { None }
                },
            )
            .collect()
    }

    #[test]
    fn the_title_keeps_its_place_when_the_contents_scroll_under_it() {
        // Setup SUT
        let context = settings_context();
        let (unscrolled_output, _) = draw_page(&context, "Advanced", 2000.0, 0.0);

        // Exercise
        draw_page(&context, "Advanced", 2000.0, 300.0);
        let (scrolled_output, scroll_area_output) = draw_page(&context, "Advanced", 2000.0, 0.0);

        // Verify
        assert_eq!(scroll_area_output.state.clamped_offset().y, 300.0);
        assert_eq!(text_position(&scrolled_output, "Advanced"), text_position(&unscrolled_output, "Advanced"));
    }

    #[test]
    fn the_contents_scroll_from_just_below_the_title() {
        // Setup SUT
        let context = settings_context();

        // Exercise
        let (full_output, scroll_area_output) = draw_page(&context, "Advanced", 2000.0, 0.0);

        // Verify: the title's line, then the gap, within the rounding of the
        // line's height to whole pixels.
        let title_top = text_position(&full_output, "Advanced").unwrap().y;
        let title_height = context.fonts_mut(|fonts| fonts.row_height(&Typeface::bold(TITLE_SIZE)));
        let scrolling_top = scroll_area_output.inner_rect.top();
        assert!((scrolling_top - (title_top + title_height + TITLE_GAP)).abs() < 1.0, "{scrolling_top}");
    }

    #[test]
    fn a_page_that_fits_does_not_scroll() {
        // Setup SUT
        let context = settings_context();
        draw_page(&context, "Advanced", 200.0, 0.0);

        // Exercise
        draw_page(&context, "Advanced", 200.0, 300.0);
        let (_, scroll_area_output) = draw_page(&context, "Advanced", 200.0, 0.0);

        // Verify
        assert_eq!(scroll_area_output.state.clamped_offset().y, 0.0);
    }

    #[test]
    fn a_page_that_fits_shows_no_fade() {
        // Setup SUT
        let context = settings_context();
        draw_page(&context, "Advanced", 200.0, 0.0);

        // Exercise
        let (full_output, _) = draw_page(&context, "Advanced", 200.0, 0.0);

        // Verify
        assert_eq!(fades(&full_output), Vec::new());
    }

    #[test]
    fn a_taller_page_at_its_top_fades_only_its_bottom_edge() {
        // Setup SUT
        let context = settings_context();
        draw_page(&context, "Advanced", 2000.0, 0.0);

        // Exercise
        let (full_output, scroll_area_output) = draw_page(&context, "Advanced", 2000.0, 0.0);

        // Verify
        let inner_rect = scroll_area_output.inner_rect;
        assert_eq!(
            fades(&full_output),
            vec![Rect::from_x_y_ranges(inner_rect.x_range(), inner_rect.bottom() - FADE_HEIGHT..=inner_rect.bottom())]
        );
    }

    #[test]
    fn a_scrolled_page_fades_its_contents_just_below_the_title() {
        // Setup SUT
        let context = settings_context();
        draw_page(&context, "Advanced", 2000.0, 0.0);
        draw_page(&context, "Advanced", 2000.0, 300.0);

        // Exercise
        let (full_output, scroll_area_output) = draw_page(&context, "Advanced", 2000.0, 0.0);

        // Verify
        let inner_rect = scroll_area_output.inner_rect;
        let top_fade = Rect::from_x_y_ranges(inner_rect.x_range(), inner_rect.top()..=inner_rect.top() + FADE_HEIGHT);
        assert!(fades(&full_output).contains(&top_fade), "{:?}", fades(&full_output));
    }

    #[test]
    fn the_scrolling_area_ends_at_the_bottom_of_the_page() {
        // Setup SUT
        let context = settings_context();

        // Exercise
        let (_, scroll_area_output) = draw_page(&context, "Advanced", 2000.0, 0.0);

        // Verify
        assert_eq!(scroll_area_output.inner_rect.bottom(), PAGE_RECT.bottom());
    }

    #[test]
    fn a_line_scrolled_into_view_from_below_stops_clear_of_the_bottom_fade() {
        // Setup SUT
        let context = settings_context();
        draw_page_with_line(&context, "Advanced", false);

        // Exercise
        draw_page_with_line(&context, "Advanced", true);
        // egui moves to a scroll target at the end of the next frame.
        draw_page_with_line(&context, "Advanced", false);
        let (line_rect, inner_rect) = draw_page_with_line(&context, "Advanced", false);

        // Verify
        assert_eq!(line_rect.bottom(), inner_rect.bottom() - FADE_HEIGHT);
    }
}
