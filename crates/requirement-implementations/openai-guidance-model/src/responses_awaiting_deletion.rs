use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use cyrano_cloud_client::CloudClient;

use crate::conversation_response_ids::ConversationResponseIds;
use crate::{GuidanceEndpoint, OpenAiResponses, ReasoningEffort};

/// How long OpenAI keeps a response that nobody deletes: a leftover older
/// than that is gone already.
const OPENAI_RESPONSE_RETENTION: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const OPENAI_FILE_NAME_PREFIX: &str = "openai";
const CYRANO_FILE_NAME_PREFIX: &str = "cyrano";

/// The responses that OpenAI keeps until the desktop app deletes them, in a
/// directory readable by the user alone: a file per conversation, named
/// after the endpoint that created its responses, with their IDs only. A
/// conversation writes each response's ID as it is created, and removes its
/// file once its end has deleted them. A file that a quit, a crash or a
/// failed deletion leaves is a leftover, which the next start deletes.
#[derive(Clone)]
pub struct ResponsesAwaitingDeletion {
    directory: PathBuf,
}

/// The endpoint that created a conversation's responses, the only one that
/// can delete them, which its file's name starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResponsesEndpoint {
    OpenAi,
    Cyrano,
}

impl ResponsesEndpoint {
    fn of(guidance_endpoint: &GuidanceEndpoint) -> ResponsesEndpoint {
        match guidance_endpoint {
            GuidanceEndpoint::OpenAi(_) => ResponsesEndpoint::OpenAi,
            GuidanceEndpoint::Cyrano(_) => ResponsesEndpoint::Cyrano,
        }
    }

    fn file_name_prefix(self) -> &'static str {
        match self {
            ResponsesEndpoint::OpenAi => OPENAI_FILE_NAME_PREFIX,
            ResponsesEndpoint::Cyrano => CYRANO_FILE_NAME_PREFIX,
        }
    }

    /// The endpoint that a file's name starts with, or none for a name that
    /// no conversation writes.
    fn of_file_name(file_name: &str) -> Option<ResponsesEndpoint> {
        match file_name.split_once('-')?.0 {
            OPENAI_FILE_NAME_PREFIX => Some(ResponsesEndpoint::OpenAi),
            CYRANO_FILE_NAME_PREFIX => Some(ResponsesEndpoint::Cyrano),
            _ => None,
        }
    }
}

/// The file of an earlier conversation, with its responses still awaiting
/// deletion.
#[derive(Debug, PartialEq, Eq)]
struct Leftover {
    responses_endpoint: ResponsesEndpoint,
    file: PathBuf,
    response_ids: Vec<String>,
}

impl ResponsesAwaitingDeletion {
    /// The responses awaiting deletion in `directory`, which the first
    /// response makes.
    pub fn new(directory: PathBuf) -> ResponsesAwaitingDeletion {
        ResponsesAwaitingDeletion { directory }
    }

    /// Deletes the responses that earlier runs left, each through the
    /// endpoint that created it: Cyrano's server with `cloud_client`, or
    /// OpenAI with the provider key that `openai_provider_key` reads, only
    /// if some are OpenAI's. It lists them at once, and deletes them on a
    /// thread of its own: call it before any conversation starts, so that
    /// none of this run's is taken for a leftover.
    pub fn delete_leftovers_in_background(
        &self,
        cloud_client: Arc<CloudClient>,
        openai_provider_key: impl FnOnce() -> String + Send + 'static,
    ) {
        let leftovers = leftovers(&self.directory, SystemTime::now());
        if leftovers.is_empty() {
            return;
        }
        thread::spawn(move || {
            let cyrano_endpoint = GuidanceEndpoint::Cyrano(cloud_client);
            let mut openai_provider_key = Some(openai_provider_key);
            let mut openai_endpoint = None;
            for leftover in leftovers {
                let guidance_endpoint = match leftover.responses_endpoint {
                    ResponsesEndpoint::Cyrano => &cyrano_endpoint,
                    ResponsesEndpoint::OpenAi => openai_endpoint.get_or_insert_with(|| {
                        let provider_key = openai_provider_key.take().map(|read| read()).unwrap_or_default();
                        // Deleting a response names no model, and reasons in no way.
                        GuidanceEndpoint::OpenAi(OpenAiResponses::new(
                            provider_key,
                            String::new(),
                            ReasoningEffort::Low,
                            false,
                        ))
                    }),
                };
                guidance_endpoint.delete_responses_awaiting_deletion(&leftover.response_ids, Some(&leftover.file));
            }
        });
    }

    /// The responses of a new conversation through `guidance_endpoint`.
    pub(crate) fn start_conversation(&self, guidance_endpoint: &GuidanceEndpoint) -> ConversationResponseIds {
        ConversationResponseIds::new(
            self.directory.clone(),
            ResponsesEndpoint::of(guidance_endpoint).file_name_prefix(),
        )
    }
}

/// The leftovers in `directory`, which `now` dates: a file older than
/// OpenAI keeps a response is removed instead, as one of a key or an account
/// since gone would otherwise be tried at every start. A failure only goes to
/// the standard error: the leftovers then wait for a later start, or for
/// OpenAI to delete them.
fn leftovers(directory: &Path, now: SystemTime) -> Vec<Leftover> {
    let directory_entries = match std::fs::read_dir(directory) {
        Ok(directory_entries) => directory_entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            eprintln!("cyrano: {}: {error}", directory.display());
            return Vec::new();
        }
    };
    directory_entries
        .filter_map(|directory_entry| {
            let file = directory_entry.ok()?.path();
            let responses_endpoint = ResponsesEndpoint::of_file_name(file.file_name()?.to_str()?)?;
            match leftover_response_ids(&file, now) {
                Ok(Some(response_ids)) => Some(Leftover { responses_endpoint, file, response_ids }),
                Ok(None) => None,
                Err(error) => {
                    eprintln!("cyrano: {}: {error}", file.display());
                    None
                }
            }
        })
        .collect()
}

/// The response IDs of `file`, or none once OpenAI has deleted them, which
/// removes the file.
fn leftover_response_ids(file: &Path, now: SystemTime) -> std::io::Result<Option<Vec<String>>> {
    let modified_time = std::fs::metadata(file)?.modified()?;
    if now.duration_since(modified_time).is_ok_and(|age| age > OPENAI_RESPONSE_RETENTION) {
        std::fs::remove_file(file)?;
        return Ok(None);
    }
    let response_ids: Vec<String> = std::fs::read_to_string(file)?.lines().map(str::to_string).collect();
    Ok(Some(response_ids))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_of_an_earlier_conversation_is_a_leftover_with_its_endpoint_and_response_ids() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let file = temporary_directory.path().join("cyrano-1765550000000000000");
        std::fs::write(&file, "resp_1\nresp_2\n").unwrap();

        // Exercise
        let leftovers = leftovers(temporary_directory.path(), SystemTime::now());

        // Verify
        assert_eq!(
            leftovers,
            [Leftover {
                responses_endpoint: ResponsesEndpoint::Cyrano,
                file,
                response_ids: vec!["resp_1".to_string(), "resp_2".to_string()],
            }]
        );
    }

    #[test]
    fn a_file_older_than_openai_keeps_responses_is_removed_and_no_leftover() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let file = temporary_directory.path().join("openai-1765550000000000000");
        std::fs::write(&file, "resp_1\n").unwrap();
        let modified_time = std::fs::metadata(&file).unwrap().modified().unwrap();

        // Exercise
        let leftovers = leftovers(temporary_directory.path(), modified_time + Duration::from_secs(31 * 24 * 60 * 60));

        // Verify
        assert_eq!((leftovers, file.exists()), (Vec::new(), false));
    }

    #[test]
    fn without_the_directory_there_is_no_leftover() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();

        // Exercise
        let leftovers = leftovers(&temporary_directory.path().join("responses-awaiting-deletion"), SystemTime::now());

        // Verify
        assert_eq!(leftovers, Vec::new());
    }

    #[test]
    fn a_conversation_writes_its_responses_to_a_file_that_the_next_start_finds_as_a_leftover() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let responses_awaiting_deletion = ResponsesAwaitingDeletion::new(temporary_directory.path().to_path_buf());
        let mut conversation_response_ids = responses_awaiting_deletion.start_conversation(&GuidanceEndpoint::OpenAi(
            OpenAiResponses::new(String::new(), String::new(), ReasoningEffort::Low, false),
        ));

        // Exercise
        conversation_response_ids.record("resp_1".to_string());

        // Verify
        let leftovers = leftovers(temporary_directory.path(), SystemTime::now());
        assert_eq!(
            leftovers
                .iter()
                .map(|leftover| (leftover.responses_endpoint, leftover.response_ids.clone()))
                .collect::<Vec<_>>(),
            [(ResponsesEndpoint::OpenAi, vec!["resp_1".to_string()])]
        );
    }
}
