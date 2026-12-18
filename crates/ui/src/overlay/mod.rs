mod backdrop;
mod backdrop_distance;
mod backdrop_shape;
mod blink_cycle;
mod expression_fade;
mod marked_target;
mod mascot_distance_field;
mod mascot_expression;
mod mascot_images;
mod paint_blinking_eye;
mod paint_dimming_around;
mod paint_eye_glow;
mod paint_mascot;
mod paint_overlay;
mod paint_target_marks;
mod ring_around;
mod screen_mapping;
mod triangle;

pub(crate) use backdrop::Backdrop;
pub(crate) use marked_target::marked_target;
pub(crate) use mascot_expression::MascotExpression;
pub(crate) use mascot_images::MascotImages;
// The gallery's framebuffer is tested on the dimming's own fans.
#[cfg(test)]
pub(crate) use paint_dimming_around::paint_dimming_around;
pub(crate) use paint_mascot::paint_mascot;
pub(crate) use paint_overlay::{OverlayEffects, paint_overlay};
pub(crate) use paint_target_marks::RING_RADIUS;
pub(crate) use ring_around::ring_around;
pub(crate) use screen_mapping::ScreenMapping;
