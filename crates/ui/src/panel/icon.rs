use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

use crate::panel::icon_outlines::{ANSWER_HANDSET, HANDSET_DOWN};
use crate::theme::BADGE_ICON_SIZE;

/// How far the decline's handset is turned from the answer's, clockwise.
const DECLINE_TURN: f32 = 0.75 * PI;

/// The stroke icons of the canvas, drawn in a 24-unit box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Icon {
    Microphone,
    /// The microphone, crossed out.
    MicrophoneOff,
    Check,
    Cross,
    /// The speaker without its sound waves.
    SpeakerCone,
    /// The sound wave next to the cone.
    InnerSoundWave,
    /// The wider sound wave, outside the inner one.
    OuterSoundWave,
    ArrowRight,
    Back,
    /// A round arrow: try again.
    Retry,
    /// A telephone's handset laid down: the end of a call.
    HandsetDown,
    /// A telephone's handset, as the canvas of a helper call draws it:
    /// answering the helper call, and a missed call.
    AnswerHandset,
    /// The answer's handset turned by 135 degrees: declining the helper call.
    DeclineHandset,
    /// An exclamation mark: what needs attention.
    Exclamation,
    /// An exclamation mark in a triangle: a warning, such as a likely scam.
    Warning,
    /// A list choice's arrow, and a long indication's next page.
    ChevronRight,
    /// Back to a long indication's first page.
    ChevronLeft,
    /// An arrow down onto a line: a new version to install.
    Download,
    /// A clock's face: later.
    Clock,
}

impl Icon {
    pub(crate) fn paint(self, painter: &Painter, centre: Pos2, size: f32, colour: Color32) {
        self.paint_stroked(painter, centre, size, self.stroke_width(), colour);
    }

    /// Paints the icon in a status disc, as large as the canvas draws it
    /// there, the same for every icon but the answer's handset, which the
    /// canvas draws smaller and bolder there than in a pill.
    pub(crate) fn paint_in_badge(self, painter: &Painter, centre: Pos2, colour: Color32) {
        match self {
            Icon::AnswerHandset => self.paint_stroked(painter, centre, 30.0, 2.6, colour),
            Icon::Microphone
            | Icon::MicrophoneOff
            | Icon::Check
            | Icon::Cross
            | Icon::SpeakerCone
            | Icon::InnerSoundWave
            | Icon::OuterSoundWave
            | Icon::ArrowRight
            | Icon::Back
            | Icon::Retry
            | Icon::HandsetDown
            | Icon::DeclineHandset
            | Icon::Exclamation
            | Icon::Warning
            | Icon::ChevronRight
            | Icon::ChevronLeft
            | Icon::Download
            | Icon::Clock => self.paint(painter, centre, BADGE_ICON_SIZE, colour),
        }
    }

    /// Paints the icon `size` wide, with a stroke `stroke_width` wide in its
    /// 24-unit box.
    fn paint_stroked(self, painter: &Painter, centre: Pos2, size: f32, stroke_width: f32, colour: Color32) {
        let scale = size / 24.0;
        let point = |x: f32, y: f32| centre + (vec2(x, y) - Vec2::splat(12.0)) * scale;
        let stroke = Stroke::new(stroke_width * scale, colour);
        let polyline = |points: &[(f32, f32)]| Shape::line(points.iter().map(|&(x, y)| point(x, y)).collect(), stroke);
        let arc = |cx: f32, cy: f32, radius: f32, from: f32, to: f32| {
            let points = (0..=16)
                .map(|index| {
                    let angle = from + (to - from) * index as f32 / 16.0;
                    point(cx + radius * angle.cos(), cy + radius * angle.sin())
                })
                .collect();
            Shape::line(points, stroke)
        };
        let microphone = || {
            vec![
                Shape::rect_stroke(
                    Rect::from_two_pos(point(9.0, 3.0), point(15.0, 14.0)),
                    3.0 * scale,
                    stroke,
                    StrokeKind::Middle,
                ),
                arc(12.0, 11.0, 7.0, PI, 0.0),
                polyline(&[(12.0, 18.0), (12.0, 21.0)]),
            ]
        };
        let shapes = match self {
            Icon::Microphone => microphone(),
            Icon::MicrophoneOff => {
                let mut shapes = microphone();
                shapes.push(polyline(&[(4.0, 4.0), (20.0, 20.0)]));
                shapes
            }
            Icon::Check => vec![polyline(&[(5.0, 12.5), (9.5, 17.0), (19.0, 7.5)])],
            Icon::Cross => vec![polyline(&[(6.0, 6.0), (18.0, 18.0)]), polyline(&[(18.0, 6.0), (6.0, 18.0)])],
            Icon::SpeakerCone => {
                vec![polyline(&[
                    (4.0, 9.0),
                    (4.0, 15.0),
                    (8.0, 15.0),
                    (13.0, 19.0),
                    (13.0, 5.0),
                    (8.0, 9.0),
                    (4.0, 9.0),
                ])]
            }
            Icon::InnerSoundWave => vec![arc(12.93, 12.0, 5.0, -0.775, 0.775)],
            Icon::OuterSoundWave => vec![arc(12.78, 12.0, 9.0, -0.807, 0.807)],
            Icon::ArrowRight => {
                vec![polyline(&[(5.0, 12.0), (19.0, 12.0)]), polyline(&[(13.0, 6.0), (19.0, 12.0), (13.0, 18.0)])]
            }
            Icon::Back => vec![
                polyline(&[(9.0, 7.0), (4.0, 12.0), (9.0, 17.0)]),
                polyline(&[(4.0, 12.0), (14.0, 12.0)]),
                arc(14.0, 18.0, 6.0, -FRAC_PI_2, 0.0),
            ],
            Icon::Retry => {
                vec![arc(12.0, 12.0, 7.5, PI, -0.75 * PI), polyline(&[(4.5, 4.5), (4.5, 8.5), (8.5, 8.5)])]
            }
            Icon::HandsetDown => {
                vec![Shape::closed_line(HANDSET_DOWN.iter().map(|&(x, y)| point(x, y)).collect(), stroke)]
            }
            Icon::AnswerHandset => {
                vec![Shape::closed_line(ANSWER_HANDSET.iter().map(|&(x, y)| point(x, y)).collect(), stroke)]
            }
            Icon::DeclineHandset => {
                let (sine, cosine) = DECLINE_TURN.sin_cos();
                // Turned about the box's centre: clockwise, as y points down.
                let turned = |(x, y): (f32, f32)| {
                    let (dx, dy) = (x - 12.0, y - 12.0);
                    point(12.0 + dx * cosine - dy * sine, 12.0 + dx * sine + dy * cosine)
                };
                vec![Shape::closed_line(ANSWER_HANDSET.iter().copied().map(turned).collect(), stroke)]
            }
            Icon::Exclamation => vec![
                polyline(&[(12.0, 5.0), (12.0, 14.0)]),
                // The dot, as a round cap of the stroke's width.
                Shape::circle_filled(point(12.0, 19.0), stroke.width / 2.0, colour),
            ],
            Icon::Warning => vec![
                Shape::closed_line(vec![point(12.0, 3.0), point(22.0, 21.0), point(2.0, 21.0)], stroke),
                polyline(&[(12.0, 10.0), (12.0, 15.0)]),
                Shape::circle_filled(point(12.0, 18.0), stroke.width / 2.0, colour),
            ],
            Icon::ChevronRight => vec![polyline(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)])],
            Icon::ChevronLeft => vec![polyline(&[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)])],
            Icon::Download => vec![
                polyline(&[(12.0, 4.0), (12.0, 15.0)]),
                polyline(&[(7.0, 10.5), (12.0, 15.5), (17.0, 10.5)]),
                polyline(&[(5.0, 20.0), (19.0, 20.0)]),
            ],
            Icon::Clock => vec![arc(12.0, 12.0, 8.5, 0.0, TAU), polyline(&[(12.0, 7.5), (12.0, 12.0), (15.0, 14.0)])],
        };
        painter.extend(shapes);
    }

    /// The canvas's stroke width, in the 24-unit box.
    fn stroke_width(self) -> f32 {
        match self {
            Icon::Check | Icon::ArrowRight | Icon::Exclamation => 2.8,
            Icon::Cross | Icon::Back | Icon::Warning => 2.6,
            Icon::Microphone
            | Icon::SpeakerCone
            | Icon::InnerSoundWave
            | Icon::OuterSoundWave
            | Icon::Retry
            | Icon::AnswerHandset
            | Icon::ChevronRight
            | Icon::ChevronLeft
            | Icon::Download
            | Icon::Clock => 2.4,
            Icon::MicrophoneOff | Icon::HandsetDown | Icon::DeclineHandset => 2.2,
        }
    }
}
