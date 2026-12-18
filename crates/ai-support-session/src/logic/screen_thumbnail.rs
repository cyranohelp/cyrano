use crate::Screenshot;

const COLUMNS: u32 = 48;
const ROWS: u32 = 30;
/// Each cell averages this many samples along each side.
const SAMPLES_PER_SIDE: u32 = 3;
/// Mean luminance difference, from 0 to 255, below which two thumbnails are
/// nearly identical. A spinner or a blinking cursor stays well below it.
const NEARLY_IDENTICAL_DIFFERENCE: f64 = 1.5;

/// A small greyscale summary of a screenshot, to see whether the screen has
/// settled.
pub(crate) struct ScreenThumbnail {
    luminances: Vec<u8>,
}

impl ScreenThumbnail {
    pub(crate) fn of(screenshot: &Screenshot) -> ScreenThumbnail {
        let mut luminances = Vec::with_capacity((COLUMNS * ROWS) as usize);
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                luminances.push(cell_luminance(screenshot, column, row));
            }
        }
        ScreenThumbnail { luminances }
    }

    pub(crate) fn nearly_identical(&self, other: &ScreenThumbnail) -> bool {
        let total_difference: u64 = self
            .luminances
            .iter()
            .zip(&other.luminances)
            .map(|(luminance, other_luminance)| u64::from(luminance.abs_diff(*other_luminance)))
            .sum();
        (total_difference as f64 / self.luminances.len() as f64) < NEARLY_IDENTICAL_DIFFERENCE
    }
}

fn cell_luminance(screenshot: &Screenshot, column: u32, row: u32) -> u8 {
    let mut luminance_sum = 0u32;
    for sample_row in 0..SAMPLES_PER_SIDE {
        for sample_column in 0..SAMPLES_PER_SIDE {
            let x = sample_coordinate(column * SAMPLES_PER_SIDE + sample_column, COLUMNS, screenshot.width);
            let y = sample_coordinate(row * SAMPLES_PER_SIDE + sample_row, ROWS, screenshot.height);
            let offset = ((y * screenshot.width + x) * 4) as usize;
            let red = u32::from(screenshot.rgba[offset]);
            let green = u32::from(screenshot.rgba[offset + 1]);
            let blue = u32::from(screenshot.rgba[offset + 2]);
            luminance_sum += (red * 299 + green * 587 + blue * 114) / 1000;
        }
    }
    (luminance_sum / (SAMPLES_PER_SIDE * SAMPLES_PER_SIDE)) as u8
}

/// The pixel at the centre of sample `index` of `cells` cells across `length`.
fn sample_coordinate(index: u32, cells: u32, length: u32) -> u32 {
    let samples = u64::from(cells * SAMPLES_PER_SIDE);
    ((u64::from(index) * 2 + 1) * u64::from(length) / (samples * 2)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_screenshot(width: u32, height: u32, rgba: [u8; 4]) -> Screenshot {
        Screenshot { width, height, rgba: rgba.repeat((width * height) as usize).into(), scale_factor: 1.0 }
    }

    #[test]
    fn two_captures_of_the_same_screen_are_nearly_identical() {
        // Setup SUT
        let thumbnail = ScreenThumbnail::of(&solid_screenshot(64, 40, [10, 20, 30, 255]));

        // Exercise
        let nearly_identical =
            thumbnail.nearly_identical(&ScreenThumbnail::of(&solid_screenshot(64, 40, [10, 20, 30, 255])));

        // Verify
        assert!(nearly_identical);
    }

    #[test]
    fn a_screen_that_changed_colour_is_not_nearly_identical() {
        // Setup SUT
        let thumbnail = ScreenThumbnail::of(&solid_screenshot(64, 40, [0, 0, 0, 255]));

        // Exercise
        let nearly_identical =
            thumbnail.nearly_identical(&ScreenThumbnail::of(&solid_screenshot(64, 40, [255, 255, 255, 255])));

        // Verify
        assert!(!nearly_identical);
    }

    #[test]
    fn a_small_change_in_one_corner_is_nearly_identical() {
        // Setup SUT
        let thumbnail = ScreenThumbnail::of(&solid_screenshot(480, 300, [0, 0, 0, 255]));
        let mut changed_rgba = [0u8, 0, 0, 255].repeat(480 * 300);
        for y in 0..10 {
            for x in 0..10 {
                changed_rgba[(y * 480 + x) * 4] = 255;
            }
        }
        let changed_screenshot = Screenshot { width: 480, height: 300, rgba: changed_rgba.into(), scale_factor: 1.0 };

        // Exercise
        let nearly_identical = thumbnail.nearly_identical(&ScreenThumbnail::of(&changed_screenshot));

        // Verify
        assert!(nearly_identical);
    }
}
