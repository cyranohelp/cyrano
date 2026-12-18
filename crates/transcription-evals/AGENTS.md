# Transcription evals

- The evals stream through the desktop app's own speech recognizers, with the
  desktop app's configuration of each, the model aside. Never copy their
  protocol here.
- No clip is a real voice: `clips/make-clips.sh` makes every clip with Gemini's
  text-to-speech, from its text in `clips/clips.json`, so that it can be made
  again: `mise run transcription-evals:clips <name>`. Never record, edit or add
  a clip by hand, and never make one with a voice whose licence forbids
  publishing what it says, such as macOS's.
- A clip's text is a made-up request of the kind users say to Cyrano, with
  nothing personal: no names, addresses or numbers of real people.
- Avoid digits and words with several common spellings in a clip's text: the
  grading compares words as written, and counts a spelling's variant as an
  error.
- Clips come in every language the desktop app speaks, at least three in each.
