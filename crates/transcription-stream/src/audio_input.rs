/// What a transcription stream's thread takes next from the AI support session.
#[derive(Debug, PartialEq, Eq)]
pub enum AudioInput {
    /// The next chunk of the recording: 100 milliseconds of mono signed
    /// 16-bit little-endian PCM at the stream's rate, or less for the last.
    Chunk(Vec<u8>),
    /// No whole chunk yet: the user is still speaking.
    Waiting,
    /// The user has finished speaking, and every chunk has been taken.
    Ended,
    /// The AI support session dropped the transcription without finishing it.
    Abandoned,
}
