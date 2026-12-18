/// What a transcription stream has heard so far: each item's words.
#[derive(Debug, Default)]
pub(crate) struct HeardSpeech {
    /// In the order of their first words.
    items: Vec<HeardItem>,
    /// The item that the committed audio became, once OpenAI has said so.
    pub(crate) committed_item_id: Option<String>,
}

#[derive(Debug)]
struct HeardItem {
    item_id: String,
    transcript: String,
    completed: bool,
}

impl HeardSpeech {
    pub(crate) fn hear_delta(&mut self, item_id: &str, delta: &str) {
        let heard_item = self.item(item_id);
        if !heard_item.completed {
            heard_item.transcript.push_str(delta);
        }
    }

    pub(crate) fn hear_completed(&mut self, item_id: &str, transcript: &str) {
        let heard_item = self.item(item_id);
        heard_item.transcript = transcript.to_string();
        heard_item.completed = true;
    }

    /// Whether the committed audio's transcript has come.
    pub(crate) fn is_committed_item_completed(&self) -> bool {
        self.committed_item_id.as_ref().is_some_and(|committed_item_id| {
            self.items.iter().any(|heard_item| &heard_item.item_id == committed_item_id && heard_item.completed)
        })
    }

    /// Everything heard so far, the words of an item still in progress
    /// included.
    pub(crate) fn transcript(&self) -> String {
        joined(self.items.iter())
    }

    /// The completed items only, which the AI support session acts on.
    pub(crate) fn final_transcript(&self) -> String {
        joined(self.items.iter().filter(|heard_item| heard_item.completed))
    }

    fn item(&mut self, item_id: &str) -> &mut HeardItem {
        let index = match self.items.iter().position(|heard_item| heard_item.item_id == item_id) {
            Some(index) => index,
            None => {
                self.items.push(HeardItem {
                    item_id: item_id.to_string(),
                    transcript: String::new(),
                    completed: false,
                });
                self.items.len() - 1
            }
        };
        &mut self.items[index]
    }
}

fn joined<'a>(heard_items: impl Iterator<Item = &'a HeardItem>) -> String {
    heard_items
        .map(|heard_item| heard_item.transcript.trim())
        .filter(|transcript| !transcript.is_empty())
        .collect::<Vec<&str>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_transcript_gathers_the_deltas_of_an_item_in_progress() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();
        heard_speech.hear_delta("item_1", "Voglio");

        // Exercise
        heard_speech.hear_delta("item_1", " stampare");

        // Verify
        assert_eq!(heard_speech.transcript(), "Voglio stampare");
    }

    #[test]
    fn a_completed_transcript_replaces_the_deltas_of_its_item() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();
        heard_speech.hear_delta("item_1", "Voglio stampa");

        // Exercise
        heard_speech.hear_completed("item_1", "Voglio stampare.");

        // Verify
        assert_eq!(heard_speech.transcript(), "Voglio stampare.");
    }

    #[test]
    fn the_final_transcript_leaves_out_an_item_in_progress() {
        // Setup SUT
        let mut heard_speech = HeardSpeech::default();
        heard_speech.hear_delta("item_1", "Voglio stampa");

        // Exercise
        heard_speech.hear_completed("item_2", "Voglio stampare.");

        // Verify
        assert_eq!(heard_speech.final_transcript(), "Voglio stampare.");
    }

    #[test]
    fn the_committed_item_is_completed_once_its_transcript_comes() {
        // Setup SUT
        let mut heard_speech = HeardSpeech { committed_item_id: Some("item_1".to_string()), ..HeardSpeech::default() };

        // Exercise
        heard_speech.hear_completed("item_1", "Voglio stampare.");

        // Verify
        assert!(heard_speech.is_committed_item_completed());
    }
}
