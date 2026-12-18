use std::path::Path;
use std::sync::Arc;

use cyrano_configuration::{ConfigurationDirectory, KeyedAiProvider};
use cyrano_openai_guidance_model::ResponsesAwaitingDeletion;

use crate::cloud_client::cloud_client;
use crate::real_requirements::provider_key;

/// Deletes, on a thread of its own, the responses that OpenAI still keeps of
/// the conversations of an earlier run, which a quit, a crash or a failure
/// left: through Cyrano's server, with a client of its own, or with the
/// provider key of OpenAI, whatever the AI provider is now. Call it before
/// the first AI support session starts.
pub(crate) fn delete_leftover_responses(home: &Path) -> Result<(), String> {
    let responses_awaiting_deletion =
        ResponsesAwaitingDeletion::new(ConfigurationDirectory::of_home(home).responses_awaiting_deletion_directory());
    responses_awaiting_deletion
        .delete_leftovers_in_background(Arc::new(cloud_client(home)?), || provider_key(KeyedAiProvider::OpenAi));
    Ok(())
}
