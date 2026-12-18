use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use cyrano_ai_support_session::RequirementError;
use cyrano_cloud_client::CloudClient;

use crate::cyrano::{cyrano_guidance, end_cyrano_conversation};
use crate::model_answer::ModelAnswer;
use crate::model_query::ModelQuery;
use crate::openai::OpenAiResponses;

/// Where the queries go: OpenAI's Responses API either way, which keeps each
/// conversation's responses until its end deletes them.
pub enum GuidanceEndpoint {
    /// OpenAI, with the user's provider key.
    OpenAi(OpenAiResponses),
    /// Cyrano's server, when Cyrano is the AI provider.
    Cyrano(Arc<CloudClient>),
}

impl GuidanceEndpoint {
    pub(crate) fn answer(&self, model_query: &ModelQuery) -> Result<ModelAnswer, RequirementError> {
        match self {
            GuidanceEndpoint::OpenAi(openai_responses) => openai_responses.answer(model_query),
            GuidanceEndpoint::Cyrano(cloud_client) => cyrano_guidance(cloud_client, model_query),
        }
    }

    /// Deletes `response_ids`, which this endpoint created, and then `file`,
    /// in which they await deletion, if any. A failure keeps the file, for
    /// the next start of the desktop app to try again, and goes to the
    /// standard error.
    pub(crate) fn delete_responses_awaiting_deletion(&self, response_ids: &[String], file: Option<&Path>) {
        if let Err(failures) = self.delete_responses(response_ids) {
            for failure in failures {
                eprintln!("cyrano: a response was not deleted, the next start tries again: {failure}");
            }
            return;
        }
        if let Some(file) = file {
            match std::fs::remove_file(file) {
                // The start of the desktop app may have deleted the leftovers
                // of a conversation that ended as it started.
                Err(error) if error.kind() != ErrorKind::NotFound => {
                    eprintln!("cyrano: {}: {error}", file.display());
                }
                Err(_) | Ok(()) => {}
            }
        }
    }

    /// Deletes the responses of a conversation, or the failures of those it
    /// could not delete.
    fn delete_responses(&self, response_ids: &[String]) -> Result<(), Vec<String>> {
        let failures: Vec<String> = match self {
            GuidanceEndpoint::OpenAi(openai_responses) => response_ids
                .iter()
                .filter_map(|response_id| openai_responses.delete_response(response_id).err())
                .collect(),
            GuidanceEndpoint::Cyrano(cloud_client) => {
                end_cyrano_conversation(cloud_client, response_ids).err().into_iter().collect()
            }
        };
        if failures.is_empty() { Ok(()) } else { Err(failures) }
    }
}
