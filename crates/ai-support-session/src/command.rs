use crate::PixelRect;

/// What the user interface tells `AiSupportSession`. Commands that make no
/// sense in the current phase are ignored.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// The tray menu's first item, or the shortcut. After the desktop app did not
    /// hear, or could not listen, it listens again. During an indication, it
    /// listens for a follow-up question about the same screen, in the same
    /// conversation. While the desktop app listens or transcribes, it does
    /// nothing, and so it does after a problem that a new AI support session
    /// would meet again. At any other point of an AI support session, it ends
    /// it and starts a new one. During a remote support
    /// session, and on the screens that end it, it does nothing: the remote
    /// support session holds the microphone, and `AiSupportSession` runs one
    /// AI support session or remote support session at a time.
    StartAiSupportSession,
    /// The panel's button, or the shortcut, released or pressed again as
    /// configured: the user has finished speaking.
    FinishSpeaking,
    /// End the AI support session.
    Cancel,
    /// Try again, after the desktop app did not hear or had a problem.
    Retry,
    /// Speak the step's instruction or the indication again.
    Repeat,
    /// The user has done the manual step, or the click step that ends with
    /// the next button.
    Next,
    /// The user accepts the indication's suggested action of `index`, the
    /// main one being 0: the AI support session guides him through its
    /// request, in the same conversation.
    AcceptSuggestedAction { index: usize },
    /// The panel shows the page of `page_index` of an indication's
    /// `page_count`, the first being 0, whose part of the indication's
    /// detail is `detail_page`, `None` when it has none: a short indication
    /// has one page. The voice reads the page shown, now and on `Repeat`: the
    /// first with the indication's text, the last with its suggested
    /// actions' question. The panel sends it as soon as it shows a page, the
    /// first included, and the voice says nothing of an indication before.
    ShowIndicationPage { detail_page: Option<String>, page_index: usize, page_count: usize },
    /// A click anywhere but on the panel while the desktop app looks at the
    /// screen, which the overlay caught so that it changes nothing that the
    /// look sees: the AI support session tells the user to wait for its answer.
    ClickDuringLook,
    /// Close what the panel shows: the indication, done, cannot help, the
    /// problem, the end of a remote support session, or a missed call.
    Close,
    /// Where the panel is, so that clicks on it are not taken for clicks on the
    /// screen.
    SetPanelArea(PixelRect),
    /// End the remote support session.
    EndRemoteSupportSession,
    /// Mute the user's microphone during a remote support session, or
    /// unmute it.
    SetMicrophoneOn(bool),
    /// Answer the helper call that rings: the remote support session that
    /// answers it opens, the only way that one opens.
    AnswerHelperCall,
    /// Decline the helper call that rings.
    DeclineHelperCall,
    /// Install the update that waits for the user's yes, from the panel that
    /// offers it or the tray menu: it installs once the desktop app is idle.
    InstallUpdate,
    /// Leave the update that the panel offers for later: the panel offers it
    /// again a day later.
    PostponeUpdate,
}
