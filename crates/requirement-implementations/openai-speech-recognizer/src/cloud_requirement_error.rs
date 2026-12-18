use cyrano_ai_support_session::RequirementError;
use cyrano_cloud_client::CloudError;

/// The AI support session's error for a failed request of a transcription
/// stream. The failures that only the user can fix keep their meaning, so that
/// the AI support session tells them which; the others become a message for the developer.
pub(crate) fn cloud_requirement_error(cloud_error: CloudError) -> RequirementError {
    match cloud_error {
        CloudError::AllowanceExhausted => RequirementError::AllowanceExhausted,
        CloudError::DesktopAppOutdated => RequirementError::DesktopAppOutdated,
        CloudError::SignedOut => RequirementError::SignedOut,
        CloudError::NoPlan => RequirementError::NoPlan,
        // Only a guidance query continues a conversation.
        CloudError::NotFound | CloudError::ConversationExpired | CloudError::Other(_) => {
            RequirementError::new(format!("the speech recognizer has no stream: {cloud_error}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_revoked_sign_in_stays_a_revoked_sign_in() {
        // Exercise and verify
        assert_eq!(cloud_requirement_error(CloudError::SignedOut), RequirementError::SignedOut);
    }

    #[test]
    fn a_server_that_cannot_be_reached_becomes_a_message_for_the_developer() {
        // Exercise
        let requirement_error =
            cloud_requirement_error(CloudError::Other("Cyrano's server cannot be reached".to_string()));

        // Verify
        assert_eq!(
            requirement_error,
            RequirementError::new("the speech recognizer has no stream: Cyrano's server cannot be reached")
        );
    }
}
