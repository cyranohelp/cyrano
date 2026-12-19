//! What the desktop app shows for each answer of a run, and for each
//! screen's expected answer, painted by its own code, for the site's
//! benchmarks page.

mod expected_guidance;
mod expected_text;
mod guidance_of_json;
mod overlay_state;
mod write_overlays;

pub(crate) use write_overlays::write_overlays;
