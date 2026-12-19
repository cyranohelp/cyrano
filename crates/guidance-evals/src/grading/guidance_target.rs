use cyrano_ai_support_session::{Guidance, PixelRect, Step};

/// The target of `guidance`, for the kinds that point at one.
pub(crate) fn guidance_target(guidance: &Guidance) -> Option<PixelRect> {
    match guidance {
        Guidance::Step(Step::Click(click_step)) => Some(click_step.target),
        Guidance::Indication(indication) => Some(indication.target),
        Guidance::Step(Step::Manual(_)) | Guidance::Wait | Guidance::Done { .. } | Guidance::CannotHelp => None,
    }
}
