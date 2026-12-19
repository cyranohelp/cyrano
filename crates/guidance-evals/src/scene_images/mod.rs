//! The scene images of a benchmark: what the desktop app shows for each
//! answer, and for each screen's expected answer, painted by its own code,
//! for the site's benchmarks page.

mod benchmark_record;
mod expected_guidance;
mod expected_text;
mod guidance_of_json;
mod scene_state;
mod write_scene_images;

pub(crate) use benchmark_record::BenchmarkRecord;
pub(crate) use write_scene_images::write_scene_images;
