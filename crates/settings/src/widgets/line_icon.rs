use std::f32::consts::PI;

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind, pos2};

/// The design system's line icons, drawn with the painter on a grid of 24 by 24, so
/// that the window needs no icon font or image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineIcon {
    /// The AI provider page: a key.
    Key,
    /// The preferences page: two sliders.
    Sliders,
    /// The memory page: a clock whose ring turns back.
    History,
    /// The helpers page: two people.
    People,
    /// The permissions page: a shield with a tick.
    Shield,
    /// The advanced page: a cog.
    Cog,
    Microphone,
    Screen,
    Tick,
    /// An exclamation mark: what needs attention.
    Exclamation,
    /// A status line's icons: a ring around an i, a tick, a cross or an
    /// exclamation mark.
    InfoRing,
    TickRing,
    CrossRing,
    AttentionRing,
    /// A circling arrow, the same as the panel's "Try again": restarting.
    Restart,
    /// A cross: closing.
    Close,
    /// A plus: adding.
    Plus,
    /// A pencil: editing.
    Pencil,
    /// A bin: removing.
    Bin,
    /// A camera: choosing a photo.
    Camera,
    /// A speaker with a sound wave: listening to a voice.
    Speaker,
}

/// The points of an arc on the grid, for a circle at `centre` of `radius`,
/// from `start` to `end` radians, clockwise on the screen.
fn arc(centre: (f32, f32), radius: f32, start: f32, end: f32) -> Vec<(f32, f32)> {
    const SEGMENTS: usize = 24;
    (0..=SEGMENTS)
        .map(|index| {
            let angle = start + (end - start) * index as f32 / SEGMENTS as f32;
            (centre.0 + radius * angle.cos(), centre.1 + radius * angle.sin())
        })
        .collect()
}

impl LineIcon {
    /// Paints the icon to fill `rect`, a square, in `colour`, with lines of
    /// `line_width` on the 24-point grid.
    pub(crate) fn paint(self, painter: &Painter, rect: Rect, colour: Color32, line_width: f32) {
        let scale = rect.width() / 24.0;
        let stroke = Stroke::new(line_width * scale, colour);
        let point = |(x, y): (f32, f32)| -> Pos2 { pos2(rect.left() + x * scale, rect.top() + y * scale) };
        let line = |points: Vec<(f32, f32)>| painter.line(points.into_iter().map(point).collect(), stroke);
        let circle = |centre: (f32, f32), radius: f32| painter.circle_stroke(point(centre), radius * scale, stroke);
        // A rectangle with rounded corners, from its top left corner.
        let rounded_rectangle = |left: f32, top: f32, width: f32, height: f32, radius: f32| {
            let rectangle = Rect::from_two_pos(point((left, top)), point((left + width, top + height)));
            painter.rect_stroke(rectangle, radius * scale, stroke, StrokeKind::Middle)
        };
        // A dot, as a round cap of the line's width.
        let dot = |centre: (f32, f32)| painter.circle_filled(point(centre), stroke.width / 2.0, colour);
        match self {
            LineIcon::Key => {
                circle((8.0, 15.0), 4.0);
                line(vec![(11.0, 12.0), (20.0, 3.0)]);
                line(vec![(16.0, 7.0), (19.0, 10.0)]);
                line(vec![(14.0, 9.0), (16.0, 11.0)]);
            }
            LineIcon::Sliders => {
                line(vec![(4.0, 7.0), (14.0, 7.0)]);
                line(vec![(18.0, 7.0), (20.0, 7.0)]);
                line(vec![(4.0, 17.0), (8.0, 17.0)]);
                line(vec![(12.0, 17.0), (20.0, 17.0)]);
                circle((16.0, 7.0), 2.0);
                circle((10.0, 17.0), 2.0);
            }
            LineIcon::History => {
                // From the left, anticlockwise, round to above and to the
                // left of the centre, where the arrow's head is, as Restart.
                line(arc((12.0, 12.0), 8.5, PI, -0.75 * PI));
                line(vec![(3.5, 4.0), (3.5, 8.5), (8.0, 8.5)]);
                line(vec![(12.0, 7.5), (12.0, 12.0), (15.0, 14.0)]);
            }
            LineIcon::People => {
                circle((9.0, 8.0), 3.5);
                line(arc((9.0, 20.0), 6.5, PI, 2.0 * PI));
                circle((17.0, 9.0), 2.5);
                // A quarter of an ellipse, from above its centre to its right.
                line(
                    arc((0.0, 0.0), 1.0, -PI / 2.0, 0.0)
                        .into_iter()
                        .map(|(x, y)| (17.0 + 4.5 * x, 19.0 + 5.0 * y))
                        .collect(),
                );
            }
            LineIcon::Shield => {
                let mut outline = vec![(12.0, 3.0), (19.0, 6.0), (19.0, 11.0)];
                outline.extend([(18.4, 14.6), (16.0, 18.4), (12.0, 21.0), (8.0, 18.4), (5.6, 14.6), (5.0, 11.0)]);
                outline.extend([(5.0, 6.0), (12.0, 3.0)]);
                line(outline);
                line(vec![(9.0, 12.0), (11.0, 14.0), (15.0, 10.0)]);
            }
            LineIcon::Cog => {
                circle((12.0, 12.0), 3.0);
                for ray in 0..8 {
                    let angle = ray as f32 * PI / 4.0;
                    let (sine, cosine) = angle.sin_cos();
                    line(vec![(12.0 + 7.0 * cosine, 12.0 + 7.0 * sine), (12.0 + 10.0 * cosine, 12.0 + 10.0 * sine)]);
                }
            }
            LineIcon::Microphone => {
                rounded_rectangle(9.0, 3.0, 6.0, 11.0, 3.0);
                line(arc((12.0, 11.0), 7.0, PI, 0.0));
                line(vec![(12.0, 18.0), (12.0, 21.0)]);
            }
            LineIcon::Screen => {
                rounded_rectangle(3.0, 4.0, 18.0, 12.0, 2.0);
                line(vec![(8.0, 20.0), (16.0, 20.0)]);
                line(vec![(12.0, 16.0), (12.0, 20.0)]);
            }
            LineIcon::Tick => {
                line(vec![(5.0, 12.5), (9.5, 17.0), (19.0, 7.5)]);
            }
            LineIcon::Exclamation => {
                line(vec![(12.0, 5.0), (12.0, 14.0)]);
                dot((12.0, 19.0));
            }
            LineIcon::InfoRing => {
                circle((12.0, 12.0), 9.0);
                line(vec![(12.0, 11.0), (12.0, 17.0)]);
                dot((12.0, 7.5));
            }
            LineIcon::TickRing => {
                circle((12.0, 12.0), 9.0);
                line(vec![(8.0, 12.5), (11.0, 15.5), (16.0, 9.5)]);
            }
            LineIcon::CrossRing => {
                circle((12.0, 12.0), 9.0);
                line(vec![(9.0, 9.0), (15.0, 15.0)]);
                line(vec![(15.0, 9.0), (9.0, 15.0)]);
            }
            LineIcon::AttentionRing => {
                circle((12.0, 12.0), 9.0);
                line(vec![(12.0, 7.0), (12.0, 13.0)]);
                dot((12.0, 16.5));
            }
            LineIcon::Restart => {
                // From the left, anticlockwise, round to above and to the
                // left of the centre, where the arrow's head is.
                line(arc((12.0, 12.0), 7.5, PI, -0.75 * PI));
                line(vec![(4.5, 4.5), (4.5, 8.5), (8.5, 8.5)]);
            }
            LineIcon::Close => {
                line(vec![(6.0, 6.0), (18.0, 18.0)]);
                line(vec![(18.0, 6.0), (6.0, 18.0)]);
            }
            LineIcon::Plus => {
                line(vec![(12.0, 5.0), (12.0, 19.0)]);
                line(vec![(5.0, 12.0), (19.0, 12.0)]);
            }
            LineIcon::Pencil => {
                line(vec![(4.0, 20.0), (8.0, 20.0), (19.0, 9.0), (15.0, 5.0), (4.0, 16.0), (4.0, 20.0)]);
                line(vec![(13.5, 6.5), (17.5, 10.5)]);
            }
            LineIcon::Bin => {
                line(vec![(4.0, 7.0), (20.0, 7.0)]);
                line(vec![(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]);
                line(vec![(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)]);
            }
            LineIcon::Camera => {
                line(vec![(4.0, 8.0), (7.0, 8.0), (9.0, 5.0), (15.0, 5.0), (17.0, 8.0), (20.0, 8.0), (20.0, 19.0)]);
                line(vec![(20.0, 19.0), (4.0, 19.0), (4.0, 8.0)]);
                circle((12.0, 13.0), 3.5);
            }
            LineIcon::Speaker => {
                line(vec![(4.0, 9.0), (4.0, 15.0), (8.0, 15.0), (13.0, 19.0), (13.0, 5.0), (8.0, 9.0), (4.0, 9.0)]);
                // From (16.5, 8.5) to (16.5, 15.5), bulging to the right.
                line(arc((12.93, 12.0), 5.0, -0.775, 0.775));
            }
        }
    }
}
