//! Writes the mascot's signed distance field, which the overlay's backdrop
//! follows, from a rasterization of his body: `mascot_distance_field
//! <raster.png> <field.png>`. `scripts/render-mascot-distance-field.sh` makes
//! the raster with librsvg and runs it.
//!
//! The raster is the body of `assets/cyrano-mascot.svg`, clipped to its
//! viewBox as the overlay draws it, at `RASTER_PIXELS_PER_SAMPLE` pixels per
//! sample of the field, with a pixel's centre on each sample, and the field's
//! margin around it. The backdrop around the head is an oval, and the field is
//! each sample's exact distance to it: an ellipse fitted to the convex hull of
//! the raster's covered pixels. The tips of the feather, the brim and the
//! collar pass it by at most `TIP_ALLOWANCE`, within the darkest of the fade:
//! an ellipse that enclosed them all would stand far off the face and the
//! hat's crown, and one that followed them would no longer read as an oval.
//!
//! The body is the logo without its nose, which the drawing's clipping cuts
//! at the viewBox's right edge, where the overlay starts the nose's shaft: the
//! overlay adds the nose to the backdrop's shape as polygons of its own.
//!
//! The field is a 16-bit grey PNG: a sample's value is its distance, in
//! points, plus `INSIDE_DEPTH`, in steps of `1 / STEPS_PER_POINT`. The
//! overlay's `MascotDistanceField` reads it with the same constants.

mod ellipse;

use std::env;
use std::process::ExitCode;

use image::{ImageBuffer, Luma};

use crate::ellipse::Ellipse;

/// The raster's pixels between two samples of the field.
const RASTER_PIXELS_PER_SAMPLE: usize = 16;
/// A sample per point.
const SAMPLE_SPACING: f32 = 1.0;
const INSIDE_DEPTH: f32 = 16.0;
const STEPS_PER_POINT: f32 = 64.0;
/// How far the hull's vertices may pass the ellipse, in points: there the
/// backdrop is still 94% as dark as on its contour.
const TIP_ALLOWANCE: f64 = 4.0;
/// The share of the hull's own tilt, some 29 degrees, that the ellipse takes:
/// tilted as much, it leans with the brim and reads as a lemon rather than an
/// oval; upright, it stands far off the feather and the chin.
const ROTATION_SHARE: f64 = 0.5;

/// A point of the field, in points from its first sample.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Point {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [raster_path, field_path] = arguments.as_slice() else {
        eprintln!("usage: mascot_distance_field <raster.png> <field.png>");
        return ExitCode::FAILURE;
    };
    match write_distance_field(raster_path, field_path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("mascot_distance_field: {message}");
            ExitCode::FAILURE
        }
    }
}

fn write_distance_field(raster_path: &str, field_path: &str) -> Result<(), String> {
    let raster = image::open(raster_path).map_err(|error| format!("{raster_path}: {error}"))?.into_rgba8();
    let (width, height) = (raster.width() as usize, raster.height() as usize);
    if (width - 1) % RASTER_PIXELS_PER_SAMPLE != 0 || (height - 1) % RASTER_PIXELS_PER_SAMPLE != 0 {
        return Err(format!("the raster's sides, less one, are not multiples of {RASTER_PIXELS_PER_SAMPLE}"));
    }
    let pixels_per_point = f64::from(RASTER_PIXELS_PER_SAMPLE as u32) / f64::from(SAMPLE_SPACING);
    // The corners of the first and the last covered pixel of each row: the
    // hull of the covered pixels is the hull of these.
    let mut corners = Vec::new();
    for row in 0..height {
        let covered = |column: &usize| raster.get_pixel(*column as u32, row as u32)[3] >= 128;
        let (Some(first), Some(last)) = ((0..width).find(covered), (0..width).rev().find(covered)) else {
            continue;
        };
        for (column_edge, row_edge) in [(first, row), (first, row + 1), (last + 1, row), (last + 1, row + 1)] {
            // A pixel's centre is on a sample, so its edges are half a pixel
            // either side.
            corners.push(Point {
                x: (column_edge as f64 - 0.5) / pixels_per_point,
                y: (row_edge as f64 - 0.5) / pixels_per_point,
            });
        }
    }
    let hull = convex_hull(corners);
    if hull.len() < 3 {
        return Err("the raster covers no area".to_string());
    }
    let ellipse = Ellipse::fitted(&hull, TIP_ALLOWANCE, ROTATION_SHARE);
    let columns = (width - 1) / RASTER_PIXELS_PER_SAMPLE + 1;
    let rows = (height - 1) / RASTER_PIXELS_PER_SAMPLE + 1;
    let field = ImageBuffer::<Luma<u16>, Vec<u16>>::from_fn(columns as u32, rows as u32, |column, row| {
        let sample =
            Point { x: f64::from(column) * f64::from(SAMPLE_SPACING), y: f64::from(row) * f64::from(SAMPLE_SPACING) };
        let distance = ellipse.signed_distance(sample) as f32;
        Luma([((distance + INSIDE_DEPTH) * STEPS_PER_POINT).round().clamp(0.0, f32::from(u16::MAX)) as u16])
    });
    field.save(field_path).map_err(|error| format!("{field_path}: {error}"))
}

/// The convex hull of `points`, without collinear vertices, its inside on
/// the side of each edge where `cross` is positive: Andrew's monotone chain.
fn convex_hull(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut hull: Vec<Point> = Vec::with_capacity(points.len() + 1);
    for pass in 0..2 {
        let chain_start = hull.len();
        for &point in &points {
            while hull.len() >= chain_start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0.0 {
                hull.pop();
            }
            hull.push(point);
        }
        // Each chain ends where the other starts.
        hull.pop();
        if pass == 0 {
            points.reverse();
        }
    }
    hull
}

/// Positive when `a`, `b`, `c` turn one way, negative the other, and 0 in a
/// line.
fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}
