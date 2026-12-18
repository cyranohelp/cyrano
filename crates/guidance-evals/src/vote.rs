use cyrano_ai_support_session::{Guidance, PixelRect, Step};

use crate::eval_cases::GuidanceKind;

/// Combines the guidance of several queries on the same turn into the one
/// the AI support session would show: of the kind most of them give, the earliest on a
/// tie, and of that kind the one whose target is nearest the median of their
/// targets' centres, so that an outlier never wins. Unlike the old evals, it
/// picks one real guidance rather than averaging targets, so that its text
/// names the element its target is on.
pub(crate) fn vote(guidance_list: Vec<Guidance>) -> Option<Guidance> {
    let kinds: Vec<GuidanceKind> = guidance_list.iter().map(GuidanceKind::of).collect();
    let most_common_kind = *kinds.iter().max_by_key(|kind| {
        (kinds.iter().filter(|other_kind| other_kind == kind).count(), std::cmp::Reverse(position(&kinds, **kind)))
    })?;
    let guidance_of_kind: Vec<Guidance> =
        guidance_list.into_iter().filter(|guidance| GuidanceKind::of(guidance) == most_common_kind).collect();
    let centres: Vec<(f64, f64)> = guidance_of_kind.iter().filter_map(target_centre).collect();
    if centres.len() < guidance_of_kind.len() || centres.is_empty() {
        return guidance_of_kind.into_iter().next();
    }
    let median_centre = (median(centres.iter().map(|centre| centre.0)), median(centres.iter().map(|centre| centre.1)));
    let distance = |centre: (f64, f64)| (centre.0 - median_centre.0).hypot(centre.1 - median_centre.1);
    guidance_of_kind
        .into_iter()
        .zip(centres)
        .min_by(|(_, a), (_, b)| distance(*a).total_cmp(&distance(*b)))
        .map(|(guidance, _)| guidance)
}

fn position(kinds: &[GuidanceKind], kind: GuidanceKind) -> usize {
    kinds.iter().position(|other_kind| *other_kind == kind).unwrap_or(usize::MAX)
}

fn target_centre(guidance: &Guidance) -> Option<(f64, f64)> {
    let target: PixelRect = match guidance {
        Guidance::Step(Step::Click(click_step)) => click_step.target,
        Guidance::Indication(indication) => indication.target,
        Guidance::Step(Step::Manual(_)) | Guidance::Wait | Guidance::Done { .. } | Guidance::CannotHelp => return None,
    };
    Some((target.x + target.width / 2.0, target.y + target.height / 2.0))
}

fn median(values: impl Iterator<Item = f64>) -> f64 {
    let mut sorted_values: Vec<f64> = values.collect();
    sorted_values.sort_by(f64::total_cmp);
    let middle = sorted_values.len() / 2;
    if sorted_values.len() % 2 == 1 {
        sorted_values[middle]
    } else {
        (sorted_values[middle - 1] + sorted_values[middle]) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::ClickStep;

    use super::*;

    #[test]
    fn the_kind_that_most_guidance_has_wins() {
        // Exercise
        let voted_guidance = vote(vec![
            Guidance::CannotHelp,
            Guidance::Step(Step::Click(ClickStep {
                instruction: "Click here.".to_string(),
                detail: None,
                target: PixelRect { x: 95.0, y: 95.0, width: 10.0, height: 10.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            })),
            Guidance::Step(Step::Click(ClickStep {
                instruction: "Click here.".to_string(),
                detail: None,
                target: PixelRect { x: 97.0, y: 95.0, width: 10.0, height: 10.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            })),
        ]);

        // Verify
        assert_eq!(
            voted_guidance,
            Some(Guidance::Step(Step::Click(ClickStep {
                instruction: "Click here.".to_string(),
                detail: None,
                target: PixelRect { x: 95.0, y: 95.0, width: 10.0, height: 10.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            })))
        );
    }

    #[test]
    fn a_tie_goes_to_the_earliest_kind() {
        // Exercise
        let voted_guidance = vote(vec![Guidance::Wait, Guidance::CannotHelp]);

        // Verify
        assert_eq!(voted_guidance, Some(Guidance::Wait));
    }

    #[test]
    fn the_target_nearest_the_median_centre_wins_over_an_outlier() {
        // Exercise
        let voted_guidance = vote(vec![
            Guidance::Step(Step::Click(ClickStep {
                instruction: "Click here.".to_string(),
                detail: None,
                target: PixelRect { x: 895.0, y: 35.0, width: 10.0, height: 10.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            })),
            Guidance::Step(Step::Click(ClickStep {
                instruction: "Click here.".to_string(),
                detail: None,
                target: PixelRect { x: 195.0, y: 295.0, width: 10.0, height: 10.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            })),
            Guidance::Step(Step::Click(ClickStep {
                instruction: "Click here.".to_string(),
                detail: None,
                target: PixelRect { x: 199.0, y: 297.0, width: 10.0, height: 10.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            })),
        ]);

        // Verify
        assert_eq!(
            voted_guidance,
            Some(Guidance::Step(Step::Click(ClickStep {
                instruction: "Click here.".to_string(),
                detail: None,
                target: PixelRect { x: 199.0, y: 297.0, width: 10.0, height: 10.0 },
                recovery: false,
                completes_request: false,
                caution_level: None,
            })))
        );
    }

    #[test]
    fn no_guidance_has_no_vote() {
        // Exercise and verify
        assert_eq!(vote(Vec::new()), None);
    }
}
