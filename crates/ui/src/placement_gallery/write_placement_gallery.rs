use std::fs;
use std::path::Path;

use crate::placement_gallery::gallery_cases::gallery_cases;
use crate::placement_gallery::gallery_index::gallery_index;
use crate::placement_gallery::render_gallery_case::render_gallery_case;

/// Renders every case of the placement gallery into `results_directory`, one
/// PNG each, with `index.html`, which shows them all with their
/// descriptions. The images come from the desktop app's own placement and
/// painting, offscreen, so that the developer can judge where the panel and
/// the mascot go before any change to it. Returns the index page's path.
pub fn write_placement_gallery(results_directory: &Path) -> Result<String, String> {
    fs::create_dir_all(results_directory)
        .map_err(|error| format!("cannot create {}: {error}", results_directory.display()))?;
    let gallery_cases = gallery_cases();
    for gallery_case in &gallery_cases {
        let image_path = results_directory.join(format!("{}.png", gallery_case.name));
        render_gallery_case(gallery_case)
            .save(&image_path)
            .map_err(|error| format!("cannot write {}: {error}", image_path.display()))?;
        println!("{}", image_path.display());
    }
    let index_path = results_directory.join("index.html");
    fs::write(&index_path, gallery_index(&gallery_cases))
        .map_err(|error| format!("cannot write {}: {error}", index_path.display()))?;
    Ok(index_path.display().to_string())
}
