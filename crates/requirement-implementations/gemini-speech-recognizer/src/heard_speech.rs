/// What a transcription stream has heard so far. The stream is one turn of
/// speech, which Gemini transcribes in segments, each ending at a pause: it
/// guesses at the current segment as the user speaks, then gives the
/// segment's final transcription, a piece of the turn's final transcript.
#[derive(Debug, Default)]
pub(crate) struct HeardSpeech {
    /// The final pieces so far, joined by spaces.
    final_transcript: String,
    /// The current segment's words so far, which more speech may revise:
    /// each interim transcription replaces the one before, and the segment's
    /// final piece replaces it.
    interim_transcript: String,
    /// The desktop app has told Gemini that the user has finished speaking.
    activity_ended: bool,
    /// Gemini has finished the turn since then: the final transcript is
    /// whole.
    complete: bool,
}

impl HeardSpeech {
    /// The desktop app has sent the end of the user's activity: only a turn
    /// that Gemini completes after it ends the stream.
    pub(crate) fn end_activity(&mut self) {
        self.activity_ended = true;
    }

    /// Gemini has completed a turn. One completed while the user still
    /// speaks ends nothing: more speech and its pieces follow.
    pub(crate) fn hear_turn_complete(&mut self) {
        if self.activity_ended {
            self.complete = true;
        }
    }

    pub(crate) fn is_complete(&self) -> bool {
        self.complete
    }

    pub(crate) fn hear_interim(&mut self, text: String) {
        self.interim_transcript = text;
    }

    /// Appends a segment's final piece, with a space between it and the
    /// piece before, which Gemini does not put there itself.
    pub(crate) fn hear_final(&mut self, text: &str) {
        let piece = text.trim();
        if !piece.is_empty() {
            if !self.final_transcript.is_empty() {
                self.final_transcript.push(' ');
            }
            self.final_transcript.push_str(piece);
        }
        self.interim_transcript.clear();
    }

    /// The turn's final transcript: every final piece.
    pub(crate) fn final_transcript(&self) -> String {
        self.final_transcript.clone()
    }

    /// Everything heard so far: the final pieces, then the guesses at the
    /// current segment.
    pub(crate) fn transcript(&self) -> String {
        [self.final_transcript.as_str(), self.interim_transcript.trim()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_any_final_piece_the_transcript_is_the_interim_one() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();

        // Exercise
        heard_speech.hear_interim("Voglio stampare ".to_string());

        // Verify
        assert_eq!(heard_speech.transcript(), "Voglio stampare");
    }

    #[test]
    fn a_final_piece_replaces_the_interim_transcript_of_its_segment() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();
        heard_speech.hear_interim("Voglio stampare".to_string());

        // Exercise
        heard_speech.hear_final("Voglio stampare la lettera.");

        // Verify
        assert_eq!(heard_speech.transcript(), "Voglio stampare la lettera.");
    }

    #[test]
    fn the_next_segments_interim_transcript_follows_the_final_pieces() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();
        heard_speech.hear_final("La pagina resta bianca.");

        // Exercise
        heard_speech.hear_interim("Cosa devo".to_string());

        // Verify
        assert_eq!(heard_speech.transcript(), "La pagina resta bianca. Cosa devo");
    }

    #[test]
    fn a_turn_completed_while_the_user_still_speaks_does_not_complete_the_transcript() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();

        // Exercise
        heard_speech.hear_turn_complete();

        // Verify
        assert!(!heard_speech.is_complete());
    }

    #[test]
    fn a_turn_completed_after_the_user_has_finished_completes_the_transcript() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();
        heard_speech.hear_turn_complete();

        // Exercise
        heard_speech.end_activity();
        heard_speech.hear_turn_complete();

        // Verify
        assert!(heard_speech.is_complete());
    }

    #[test]
    fn final_pieces_are_joined_by_one_space() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();

        // Exercise
        heard_speech.hear_final("La pagina resta bianca.");
        heard_speech.hear_final(" Cosa devo fare?");

        // Verify
        assert_eq!(heard_speech.final_transcript(), "La pagina resta bianca. Cosa devo fare?");
    }
}
