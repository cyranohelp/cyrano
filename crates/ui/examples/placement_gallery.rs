//! Renders the placement gallery: an image of the overlay and the panel over
//! a made-up screen for each case, from the desktop app's own placement and
//! painting, and an index page of them all, into
//! `crates/ui/results/placement-gallery`. `mise run placement-gallery` runs
//! it.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let results_directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("results/placement-gallery");
    match cyrano_ui::write_placement_gallery(&results_directory) {
        Ok(index_path) => {
            println!("The placement gallery: {index_path}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("placement gallery: {problem}");
            ExitCode::FAILURE
        }
    }
}
