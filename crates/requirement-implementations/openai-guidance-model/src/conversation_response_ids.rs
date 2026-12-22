use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{ErrorKind, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::GuidanceEndpoint;

/// Only the user may read the directory and its files: a response ID names
/// a response that holds the user's screenshots. On Windows, which gives
/// files no mode, they take the access list of the user's Local AppData,
/// which already lets only the user, the system and the administrators in.
#[cfg(unix)]
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;
#[cfg(unix)]
const PRIVATE_FILE_MODE: u32 = 0o600;

/// The responses that OpenAI keeps for one conversation, which its end
/// deletes, and the file in which they await deletion: made at the first
/// response, it holds one ID per line, and goes once they are deleted.
pub(crate) struct ConversationResponseIds {
    /// The directory of the responses awaiting deletion.
    directory: PathBuf,
    /// What the file's name starts with: the endpoint that created the
    /// responses, the only one that can delete them.
    file_name_prefix: &'static str,
    /// The file, once the first response has made it; none before, or when
    /// it could not be made.
    file: Option<(PathBuf, File)>,
    response_ids: Vec<String>,
}

impl ConversationResponseIds {
    pub(crate) fn new(directory: PathBuf, file_name_prefix: &'static str) -> Self {
        ConversationResponseIds { directory, file_name_prefix, file: None, response_ids: Vec::new() }
    }

    /// Keeps `response_id` to delete, and writes it to the file. A failure
    /// only goes to the standard error: keeping it must not stop the AI
    /// support session, and OpenAI deletes it after 30 days.
    pub(crate) fn record(&mut self, response_id: String) {
        if let Err(error) = self.write(&response_id) {
            eprintln!("cyrano: a response awaiting deletion was not written down: {error}");
        }
        self.response_ids.push(response_id);
    }

    fn write(&mut self, response_id: &str) -> std::io::Result<()> {
        if self.file.is_none() {
            self.file = Some(create_file(&self.directory, self.file_name_prefix)?);
        }
        if let Some((_path, file)) = &mut self.file {
            file.write_all(format!("{response_id}\n").as_bytes())?;
        }
        Ok(())
    }

    /// Deletes the responses through `guidance_endpoint`, which must be the
    /// one that created them, and then the file.
    pub(crate) fn delete(&self, guidance_endpoint: &GuidanceEndpoint) {
        if self.response_ids.is_empty() {
            return;
        }
        let path = self.file.as_ref().map(|(path, _file)| path.as_path());
        guidance_endpoint.delete_responses_awaiting_deletion(&self.response_ids, path);
    }
}

/// Makes a new file in `directory`, named `<file_name_prefix>-<nanoseconds
/// since the epoch>`.
fn create_file(directory: &Path, file_name_prefix: &str) -> std::io::Result<(PathBuf, File)> {
    let mut directory_builder = DirBuilder::new();
    directory_builder.recursive(true);
    #[cfg(unix)]
    directory_builder.mode(PRIVATE_DIRECTORY_MODE);
    directory_builder.create(directory)?;
    let mut number = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    loop {
        let path = directory.join(format!("{file_name_prefix}-{number}"));
        let mut open_options = OpenOptions::new();
        open_options.append(true).create_new(true);
        #[cfg(unix)]
        open_options.mode(PRIVATE_FILE_MODE);
        match open_options.open(&path) {
            Ok(file) => return Ok((path, file)),
            // Conversations started at the same nanosecond, as the evals'
            // parallel votes may be, each take a name of their own.
            Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Arc;

    use cyrano_cloud_client::{CloudClient, DesktopAppUserAgent};

    use super::*;

    #[test]
    fn recording_responses_writes_their_ids_one_per_line() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let directory = temporary_directory.path().join("responses-awaiting-deletion");
        let mut conversation_response_ids = ConversationResponseIds::new(directory.clone(), "openai");

        // Exercise
        conversation_response_ids.record("resp_1".to_string());
        conversation_response_ids.record("resp_2".to_string());

        // Verify
        let files: Vec<PathBuf> =
            std::fs::read_dir(&directory).unwrap().map(|directory_entry| directory_entry.unwrap().path()).collect();
        assert_eq!(files.len(), 1);
        assert!(files[0].file_name().unwrap().to_str().unwrap().starts_with("openai-"));
        assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), "resp_1\nresp_2\n");
    }

    // Windows gives no file a mode: the access list of the user's Local
    // AppData keeps the file theirs.
    #[cfg(unix)]
    #[test]
    fn recording_a_response_makes_a_file_and_a_directory_that_only_the_user_reads() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let directory = temporary_directory.path().join("responses-awaiting-deletion");
        let mut conversation_response_ids = ConversationResponseIds::new(directory.clone(), "cyrano");

        // Exercise
        conversation_response_ids.record("resp_1".to_string());

        // Verify
        let file = std::fs::read_dir(&directory).unwrap().next().unwrap().unwrap().path();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!([mode(&directory), mode(&file)], [0o700, 0o600]);
    }

    #[test]
    fn two_conversations_write_their_responses_to_files_of_their_own() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let directory = temporary_directory.path().join("responses-awaiting-deletion");
        let mut first_conversation_response_ids = ConversationResponseIds::new(directory.clone(), "openai");
        let mut second_conversation_response_ids = ConversationResponseIds::new(directory.clone(), "openai");

        // Exercise
        first_conversation_response_ids.record("resp_1".to_string());
        second_conversation_response_ids.record("resp_2".to_string());

        // Verify
        let mut file_contents: Vec<String> = std::fs::read_dir(&directory)
            .unwrap()
            .map(|directory_entry| std::fs::read_to_string(directory_entry.unwrap().path()).unwrap())
            .collect();
        file_contents.sort();
        assert_eq!(file_contents, ["resp_1\n", "resp_2\n"]);
    }

    #[test]
    fn responses_that_cannot_be_deleted_keep_their_file() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let directory = temporary_directory.path().join("responses-awaiting-deletion");
        let mut conversation_response_ids = ConversationResponseIds::new(directory.clone(), "cyrano");
        conversation_response_ids.record("resp_1".to_string());
        // Signed out: no account is stored, so the server is never asked, and
        // ending the conversation fails.
        let cloud_client = CloudClient::new(
            "http://127.0.0.1:1".to_string(),
            "http://127.0.0.1:1".to_string(),
            temporary_directory.path().join("account.json"),
            &DesktopAppUserAgent::parse("cyrano/0.2.0 (macos)").unwrap(),
        );
        let guidance_endpoint = GuidanceEndpoint::Cyrano(Arc::new(cloud_client));

        // Exercise
        conversation_response_ids.delete(&guidance_endpoint);

        // Verify
        let files: Vec<PathBuf> =
            std::fs::read_dir(&directory).unwrap().map(|directory_entry| directory_entry.unwrap().path()).collect();
        assert_eq!(files.len(), 1);
        assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), "resp_1\n");
    }
}
