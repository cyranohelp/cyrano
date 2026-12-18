use cyrano_theme::YELLOW;
use eframe::egui::epaint::Vertex;
use eframe::egui::{
    Color32, ColorImage, Context, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureFilter, TextureHandle,
    TextureOptions, Vec2, pos2, vec2,
};

use crate::overlay::expression_fade::ExpressionFade;
use crate::overlay::mascot_expression::MascotExpression;
use crate::placement::MascotPose;

/// The body with each expression, `assets/cyrano-mascot.svg` and its neutral
/// and worried expressions rendered four times their size in points, so that they stay
/// sharp on a display of two pixels per point, by
/// `scripts/render-mascot-bodies.sh`. They share one outline.
/// The shared body is opaque only where all three are: their mouths, brows
/// and eye are all holes in it.
const SMILING_BODY_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-mascot-548.png");
const NEUTRAL_BODY_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-mascot-neutral-548.png");
const WORRIED_BODY_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-mascot-worried-548.png");
const SHARED_BODY_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-mascot-shared-548.png");
/// The body's shadow, which fits every expression: the body in black, blurred, with this much room around
/// it, in points.
const SHADOW_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-mascot-shadow-548.png");
const SHADOW_PADDING: f32 = 16.0;
/// The canvas's drop shadow falls this far down.
const SHADOW_OFFSET: Vec2 = vec2(0.0, 8.0);

/// The mascot's images, loaded once, and the expression they show.
pub(crate) struct MascotImages {
    smiling_body: TextureHandle,
    neutral_body: TextureHandle,
    worried_body: TextureHandle,
    shared_body: TextureHandle,
    shadow: TextureHandle,
    expression_fade: ExpressionFade,
}

impl MascotImages {
    pub(crate) fn load(context: &Context) -> MascotImages {
        MascotImages {
            smiling_body: load_texture(context, "mascot_smiling_body", SMILING_BODY_PNG),
            neutral_body: load_texture(context, "mascot_neutral_body", NEUTRAL_BODY_PNG),
            worried_body: load_texture(context, "mascot_worried_body", WORRIED_BODY_PNG),
            shared_body: load_texture(context, "mascot_shared_body", SHARED_BODY_PNG),
            shadow: load_texture(context, "mascot_shadow", SHADOW_PNG),
            expression_fade: ExpressionFade::new(),
        }
    }

    /// Shows `expression` from `time` on, fading into it from the expression shown.
    pub(crate) fn show_expression(&mut self, expression: MascotExpression, time: f64) {
        self.expression_fade.aim(expression, time);
    }

    /// Shows the smiling expression at once, for the next AI support session.
    pub(crate) fn reset_expression(&mut self) {
        self.expression_fade.reset();
    }

    /// Whether one expression still fades into another at `time`.
    pub(crate) fn changing_expression(&self, time: f64) -> bool {
        self.expression_fade.fading(time)
    }

    fn body(&self, expression: MascotExpression) -> &TextureHandle {
        match expression {
            MascotExpression::Smiling => &self.smiling_body,
            MascotExpression::Neutral => &self.neutral_body,
            MascotExpression::Worried => &self.worried_body,
        }
    }

    /// Paints the mascot in `mascot_pose`, with its drop shadow, and his
    /// expression as it is at `time`. While it changes, the shared body is
    /// opaque beneath the old expression fading out and the new one fading
    /// in, so that the body stays and only the features fade: a hole that only
    /// the old one has fills in, and one that only the new one has opens.
    /// `opacity` fades him in and out.
    pub(crate) fn paint(&self, painter: &Painter, mascot_pose: &MascotPose, opacity: f32, time: f64) {
        let expression_blend = self.expression_fade.blend(time);
        let shaft = rect_corners(mascot_pose.shaft_rect()).map(|corner| mascot_pose.overlay_point(corner));
        let head = mascot_pose.head_points().map(|head_point| mascot_pose.overlay_point(head_point));
        let shadow_rect = mascot_pose.body_rect().expand(SHADOW_PADDING);
        let shadow_corners = rect_corners(shadow_rect).map(|corner| mascot_pose.overlay_point(corner) + SHADOW_OFFSET);
        painter.add(textured_quad(&self.shadow, shadow_corners, Color32::WHITE.gamma_multiply(opacity)));
        let body_corners = rect_corners(mascot_pose.body_rect()).map(|corner| mascot_pose.overlay_point(corner));
        let tint = |weight: f32| Color32::WHITE.gamma_multiply(opacity * weight);
        // Without a fade, the expression's body alone, so that fading the
        // mascot in and out stacks no second layer.
        if expression_blend.progress < 1.0 {
            painter.add(textured_quad(&self.shared_body, body_corners, tint(1.0)));
            let from_body = self.body(expression_blend.from);
            painter.add(textured_quad(from_body, body_corners, tint(1.0 - expression_blend.progress)));
        }
        painter.add(textured_quad(self.body(expression_blend.to), body_corners, tint(expression_blend.progress)));
        let yellow = YELLOW.gamma_multiply(opacity);
        painter.add(Shape::convex_polygon(shaft.to_vec(), yellow, Stroke::NONE));
        painter.add(Shape::convex_polygon(head.to_vec(), yellow, Stroke::NONE));
    }
}

fn load_texture(context: &Context, name: &str, png: &[u8]) -> TextureHandle {
    // The PNGs are embedded at build time, and the tests decode them.
    let icon_data = eframe::icon_data::from_png_bytes(png).expect("an embedded mascot image is a valid PNG");
    let image =
        ColorImage::from_rgba_unmultiplied([icon_data.width as usize, icon_data.height as usize], &icon_data.rgba);
    // Drawn smaller than the image, so mipmaps keep the edges smooth.
    let texture_options = TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR };
    context.load_texture(name, image, texture_options)
}

/// The corners of `rect` from its top-left, clockwise, as offsets from the
/// mascot's own origin.
fn rect_corners(rect: Rect) -> [Vec2; 4] {
    [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()].map(Pos2::to_vec2)
}

/// The whole of `texture` stretched over the four `corners`, from the image's
/// top-left, clockwise.
fn textured_quad(texture: &TextureHandle, corners: [Pos2; 4], tint: Color32) -> Mesh {
    let mut mesh = Mesh::with_texture(texture.id());
    let uvs = [pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0)];
    for (pos, uv) in corners.into_iter().zip(uvs) {
        mesh.vertices.push(Vertex { pos, uv, color: tint });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_expression_s_body_image_has_the_body_s_proportions() {
        // Exercise
        let image_ratios = [SMILING_BODY_PNG, NEUTRAL_BODY_PNG, WORRIED_BODY_PNG, SHARED_BODY_PNG].map(|body_png| {
            let icon_data = eframe::icon_data::from_png_bytes(body_png).unwrap();
            icon_data.width as f32 / icon_data.height as f32
        });

        // Verify
        let body_size = MascotPose::pointing(Pos2::ZERO, 1.0, 0.0).body_rect().size();
        assert!(image_ratios.iter().all(|image_ratio| (image_ratio - body_size.x / body_size.y).abs() < 0.01));
    }

    #[test]
    fn the_shadow_image_has_the_body_s_proportions_with_its_padding() {
        // Exercise
        let icon_data = eframe::icon_data::from_png_bytes(SHADOW_PNG).unwrap();

        // Verify
        let padded_size = MascotPose::pointing(Pos2::ZERO, 1.0, 0.0).body_rect().expand(SHADOW_PADDING).size();
        let image_ratio = icon_data.width as f32 / icon_data.height as f32;
        assert!((image_ratio - padded_size.x / padded_size.y).abs() < 0.01);
    }
}
