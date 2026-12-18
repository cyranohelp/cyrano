use crate::placement_gallery::GalleryCase;
use crate::placement_gallery::long_text_cases::long_text_cases;
use crate::placement_gallery::panel_cases::panel_cases;
use crate::placement_gallery::target_cases::target_cases;

/// Every case of the placement gallery, in the order of its index: where the
/// target is, then what the panel holds, then long indications.
pub(crate) fn gallery_cases() -> Vec<GalleryCase> {
    target_cases().into_iter().chain(panel_cases()).chain(long_text_cases()).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use eframe::egui::{Pos2, Rect};

    use super::*;
    use crate::overlay::{ScreenMapping, marked_target};

    #[test]
    fn every_gallery_case_has_a_file_name_of_its_own() {
        // Exercise
        let gallery_cases = gallery_cases();

        // Verify
        let names: HashSet<&str> = gallery_cases.iter().map(|gallery_case| gallery_case.name).collect();
        assert_eq!(names.len(), gallery_cases.len());
    }

    #[test]
    fn every_gallery_case_has_its_target_on_its_screen_as_parsing_the_guidance_models_answer_guarantees() {
        // Setup SUT
        let screen_mapping = ScreenMapping { overlay_origin: Pos2::ZERO, display_pixels_per_point: 1.0 };

        // Exercise
        let gallery_cases = gallery_cases();

        // Verify
        let off_screen: Vec<&str> = gallery_cases
            .iter()
            .filter(|gallery_case| {
                let screen = Rect::from_min_size(Pos2::ZERO, gallery_case.screen_size);
                marked_target(&gallery_case.state.phase, &screen_mapping)
                    .is_some_and(|target| !screen.contains_rect(target))
            })
            .map(|gallery_case| gallery_case.name)
            .collect();
        assert_eq!(off_screen, Vec::<&str>::new());
    }
}
