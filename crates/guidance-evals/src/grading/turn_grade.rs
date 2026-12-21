/// How a turn's guidance fared.
#[derive(Debug)]
pub(crate) struct TurnGrade {
    /// Why the turn failed, short; none when it passed.
    pub(crate) failure: Option<String>,
    /// How far the centre of the guidance's target is from the centre of the
    /// nearest expected target, in the screenshot's pixels.
    pub(crate) offset_pixels: Option<f64>,
    /// Whether the guidance's target hit only another route's targets, which
    /// ends the case.
    pub(crate) left_the_route: bool,
    /// The first of the turn's facts that the guidance does not give, as the
    /// screen writes it, when the turn failed for it alone.
    pub(crate) missing_fact: Option<String>,
}

impl TurnGrade {
    pub(crate) fn failed(failure: String) -> TurnGrade {
        TurnGrade { failure: Some(failure), offset_pixels: None, left_the_route: false, missing_fact: None }
    }

    pub(crate) fn passed(&self) -> bool {
        self.failure.is_none()
    }
}
