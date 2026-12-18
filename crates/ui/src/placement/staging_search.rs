use cyrano_ai_support_session::Phase;
use eframe::egui::{Rect, Vec2};

use crate::overlay::{ScreenMapping, marked_target, ring_around};
use crate::placement::PanelPlacement;
use crate::placement::staging::Staging;
use crate::placement::staging_at_target::{GRID_STEP, staging_at_target};
use crate::placement::tallest_panel_box_height::tallest_panel_box_height;

/// Where the panel and the mascot go for each phase, found again only when
/// what decides it changes: the search beside a target takes milliseconds,
/// and the scene asks in every frame.
pub(crate) struct StagingSearch {
    last: Option<(StagingInputs, Staging)>,
    last_tallest_box_height: Option<(StagingInputs, f32)>,
}

/// What decides a staging, or the tallest box, whose panel size is the
/// shortest box that pages.
#[derive(PartialEq)]
struct StagingInputs {
    target: Option<Rect>,
    panel_size: Vec2,
    pill_rows: u32,
    screen: Rect,
}

impl StagingSearch {
    pub(crate) fn new() -> StagingSearch {
        StagingSearch { last: None, last_tallest_box_height: None }
    }

    /// Where the panel and the mascot go for `phase`: beside what the
    /// overlay rings, the target of a step or an indication or the helper's
    /// pointer, else at rest. `pill_rows` says how many rows of pills the
    /// panel has beside its box.
    pub(crate) fn for_phase(
        &mut self,
        phase: &Phase,
        panel_size: Vec2,
        pill_rows: u32,
        screen: Rect,
        screen_mapping: &ScreenMapping,
        panel_placement: &PanelPlacement,
    ) -> Staging {
        let staging_inputs =
            StagingInputs { target: marked_target(phase, screen_mapping), panel_size, pill_rows, screen };
        if let Some((last_inputs, last_staging)) = &self.last
            && *last_inputs == staging_inputs
        {
            return *last_staging;
        }
        let staging_at_target = staging_inputs.target.and_then(|target| {
            staging_at_target(ring_around(target, screen), panel_size, pill_rows, screen, panel_placement, GRID_STEP)
        });
        // A screen too small for the panel and the mascot side by side keeps
        // them at rest, where at least the panel shows.
        let staging = staging_at_target
            .map_or_else(|| Staging::at_rest(panel_size, pill_rows, screen, panel_placement), |(staging, _)| staging);
        self.last = Some((staging_inputs, staging));
        staging
    }

    /// How tall the panel's box may grow for `phase`, as wide as
    /// `panel_size`, whose height is the shortest box in which it pages.
    pub(crate) fn tallest_box_height(
        &mut self,
        phase: &Phase,
        panel_size: Vec2,
        pill_rows: u32,
        screen: Rect,
        screen_mapping: &ScreenMapping,
        panel_placement: &PanelPlacement,
    ) -> f32 {
        let staging_inputs =
            StagingInputs { target: marked_target(phase, screen_mapping), panel_size, pill_rows, screen };
        // Only an indication's panel grows to the tallest box and pages: the
        // search, which takes milliseconds, need not run for the helper's
        // pointer as it moves.
        if !matches!(phase, Phase::Indication { .. }) {
            return screen.height();
        }
        if let Some((last_inputs, last_tallest_box_height)) = &self.last_tallest_box_height
            && *last_inputs == staging_inputs
        {
            return *last_tallest_box_height;
        }
        let ring = staging_inputs.target.map(|target| ring_around(target, screen));
        let tallest_box_height = tallest_panel_box_height(ring, panel_size, pill_rows, screen, panel_placement);
        self.last_tallest_box_height = Some((staging_inputs, tallest_box_height));
        tallest_box_height
    }
}
