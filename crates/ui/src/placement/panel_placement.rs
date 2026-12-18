/// Where the panel sits on the primary display, in points.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PanelPlacement {
    /// From the display's right edge to the panel at rest. The speech bubble
    /// keeps at least this far from both side edges.
    pub(crate) side_margin: f32,
    /// The speech bubble keeps at least this far from the display's top edge.
    pub(crate) top_margin: f32,
    /// From the display's bottom edge to the panel at rest. The speech bubble
    /// keeps at least this far from it too.
    pub(crate) bottom_margin: f32,
}

impl PanelPlacement {
    /// The canvas's placement: the panel just above a 48-point bottom bar.
    pub(crate) const CANVAS: PanelPlacement =
        PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };
}
