use std::time::Duration;

use crate::logic::activity::{Activity, Retry};
use crate::logic::looking::{self, Look};
use crate::logic::timing::{LEVEL_HISTORY, MAXIMUM_RECORDING};
use crate::logic::{Context, transitions};
use crate::requirement_traits::PendingPoll;
use crate::{Pending, QueryReason, RecordedAudio, Recording, Request, RequirementError, Transcription};

/// The microphone records, and the speech recognizer hears the audio as it
/// is recorded. The microphone opens once the knocks that start listening
/// have played, so that it does not record them: until then the listening
/// phase shows, and nothing is recorded.
pub(crate) struct Listening {
    /// `None` until the microphone opens.
    open_microphone: Option<OpenMicrophone>,
    /// When the microphone opens, or opened.
    started_at: Duration,
    levels: Vec<f32>,
    transcript: String,
    /// Whether the microphone has recorded anything yet.
    has_recorded: bool,
}

/// The microphone's recording, and the speech recognizer's transcription of
/// it.
struct OpenMicrophone {
    recording: Box<dyn Recording>,
    transcription: Box<dyn Transcription>,
}

impl Listening {
    /// Listening whose microphone opens at `microphone_opens_at`.
    pub(crate) fn new(microphone_opens_at: Duration) -> Listening {
        Listening {
            open_microphone: None,
            started_at: microphone_opens_at,
            levels: Vec::new(),
            transcript: String::new(),
            has_recorded: false,
        }
    }

    pub(crate) fn levels(&self) -> Vec<f32> {
        self.levels.clone()
    }

    pub(crate) fn transcript(&self) -> String {
        self.transcript.clone()
    }
}

/// Opens the microphone once it is due, and starts the transcription.
pub(crate) fn open_microphone_when_due(mut listening: Listening, context: &mut Context) -> Activity {
    if context.now() < listening.started_at {
        return Activity::Listening(listening);
    }
    match context.requirements.microphone.start_recording() {
        Ok(recording) => {
            let transcription = context.requirements.speech_recognizer.start_transcription();
            listening.open_microphone = Some(OpenMicrophone { recording, transcription });
            Activity::Listening(listening)
        }
        Err(error) => transitions::problem(Retry::Listening, &error, context),
    }
}

pub(crate) fn advance(mut listening: Listening, context: &mut Context) -> Activity {
    let Some(open_microphone) = &mut listening.open_microphone else {
        return open_microphone_when_due(listening, context);
    };
    let now = context.now();
    let level = open_microphone.recording.level();
    listening.levels.push(level);
    if listening.levels.len() > LEVEL_HISTORY {
        listening.levels.remove(0);
    }
    let recorded_audio = open_microphone.recording.take_audio();
    listening.has_recorded |= send_audio(open_microphone.transcription.as_mut(), recorded_audio);
    match open_microphone.transcription.transcript() {
        Ok(transcript) => listening.transcript = transcript,
        // Said at once, rather than after the user has finished speaking to
        // no one. Dropping the listening stops the microphone.
        Err(error) => return transitions::problem(Retry::Listening, &error, context),
    }
    // Listening never ends on silence: the user decides when he has finished.
    if (now - listening.started_at) >= MAXIMUM_RECORDING {
        finish(listening, context)
    } else {
        Activity::Listening(listening)
    }
}

/// Ends the recording, and waits for the final transcript. Without any audio
/// recorded, as when the microphone has yet to open, nothing was said.
pub(crate) fn finish(listening: Listening, context: &mut Context) -> Activity {
    let Listening { open_microphone, has_recorded, .. } = listening;
    let Some(OpenMicrophone { recording, mut transcription }) = open_microphone else {
        return transitions::not_heard(context);
    };
    let sent_last_audio = send_audio(transcription.as_mut(), recording.finish());
    if !(has_recorded || sent_last_audio) {
        return transitions::not_heard(context);
    }
    Activity::Transcribing(transcription.finish())
}

/// Sends `recorded_audio` to the transcription, unless it is empty. Whether
/// it was sent.
fn send_audio(transcription: &mut dyn Transcription, recorded_audio: RecordedAudio) -> bool {
    if recorded_audio.samples.is_empty() {
        return false;
    }
    transcription.send_audio(recorded_audio);
    true
}

pub(crate) fn advance_transcribing(
    pending_request: Pending<Result<Option<Request>, RequirementError>>,
    context: &mut Context,
) -> Activity {
    match pending_request.poll() {
        PendingPoll::Waiting => Activity::Transcribing(pending_request),
        // Once the conversation has started, the request is a follow-up
        // question, asked during an indication, or after a retry of one.
        PendingPoll::Ready(Ok(Some(request))) if context.record.guidance_conversation.is_some() => {
            context.record.request = Some(request.clone());
            context.record.next_query_reason = Some(QueryReason::FollowUp(request));
            looking::begin(Look::NewRequest, context)
        }
        PendingPoll::Ready(Ok(Some(request))) => {
            context.record.request = Some(request);
            looking::begin(Look::First, context)
        }
        PendingPoll::Ready(Ok(None)) => transitions::not_heard(context),
        PendingPoll::Ready(Err(error)) => transitions::problem(Retry::Listening, &error, context),
        PendingPoll::Lost => transitions::problem(
            Retry::Listening,
            &RequirementError::new("the speech recognizer stopped without an answer"),
            context,
        ),
    }
}
