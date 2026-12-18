use cyrano_ai_support_session::RequirementError;
use cyrano_cloud_client::CloudError;

/// The AI support session's error for a failed call to Cyrano's server. The failures
/// that only the user can fix keep their meaning, so that the AI support session tells
/// them which; the others become a message for the developer.
pub(crate) fn cloud_requirement_error(cloud_error: CloudError) -> RequirementError {
    match cloud_error {
        CloudError::AllowanceExhausted => RequirementError::AllowanceExhausted,
        CloudError::DesktopAppOutdated => RequirementError::DesktopAppOutdated,
        CloudError::SignedOut => RequirementError::SignedOut,
        CloudError::NoPlan => RequirementError::NoPlan,
        CloudError::ConversationExpired => RequirementError::ConversationExpired,
        CloudError::NotFound | CloudError::Other(_) => {
            RequirementError::new(format!("the guidance model: {cloud_error}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_used_up_allowance_stays_a_used_up_allowance() {
        // Exercise and verify
        assert_eq!(cloud_requirement_error(CloudError::AllowanceExhausted), RequirementError::AllowanceExhausted);
    }

    #[test]
    fn a_family_without_a_plan_stays_a_family_without_a_plan() {
        // Exercise and verify
        assert_eq!(cloud_requirement_error(CloudError::NoPlan), RequirementError::NoPlan);
    }

    #[test]
    fn an_expired_conversation_stays_an_expired_conversation() {
        // Exercise and verify
        assert_eq!(cloud_requirement_error(CloudError::ConversationExpired), RequirementError::ConversationExpired);
    }

    #[test]
    fn a_server_that_cannot_be_reached_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error =
            cloud_requirement_error(CloudError::Other("Cyrano's server cannot be reached".to_string()));

        // Verify
        assert_eq!(requirement_error, RequirementError::new("the guidance model: Cyrano's server cannot be reached"));
    }
}
