use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use cyrano_ai_support_session::{PixelRect, Screenshot};
use cyrano_cloud_client::Platform;
use serde::Deserialize;

/// A captured screenshot, from its JPEG and the JSON beside it: the platform
/// it shows, and the rectangles of its targets, by name, in its pixels.
pub(crate) struct CaseScreenshot {
    pub(crate) screenshot: Screenshot,
    pub(crate) platform: Platform,
    pub(crate) targets: HashMap<String, PixelRect>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScreenshotDescription {
    platform: Platform,
    /// Screenshot pixels per display point, as the screen capturer gives it.
    scale_factor: f64,
    targets: HashMap<String, TargetRect>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TargetRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl CaseScreenshot {
    /// The screenshot `<name>.jpg`, described by `<name>.json`, in
    /// `screenshots_directory`.
    pub(crate) fn load(screenshots_directory: &Path, name: &str) -> Result<CaseScreenshot, String> {
        let description_path = screenshots_directory.join(format!("{name}.json"));
        let description_text = std::fs::read_to_string(&description_path)
            .map_err(|error| format!("{}: {error}", description_path.display()))?;
        let screenshot_description: ScreenshotDescription = serde_json::from_str(&description_text)
            .map_err(|error| format!("{}: {error}", description_path.display()))?;
        let image_path = screenshots_directory.join(format!("{name}.jpg"));
        let rgba_image =
            image::open(&image_path).map_err(|error| format!("{}: {error}", image_path.display()))?.to_rgba8();
        let (width, height) = rgba_image.dimensions();
        Ok(CaseScreenshot {
            screenshot: Screenshot {
                width,
                height,
                rgba: Arc::from(rgba_image.into_raw()),
                scale_factor: screenshot_description.scale_factor,
            },
            platform: screenshot_description.platform,
            targets: screenshot_description
                .targets
                .into_iter()
                .map(|(target_name, target_rect)| {
                    let TargetRect { x, y, width, height } = target_rect;
                    (target_name, PixelRect { x, y, width, height })
                })
                .collect(),
        })
    }
}
