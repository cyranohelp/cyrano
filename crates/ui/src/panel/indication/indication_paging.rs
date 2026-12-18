use cyrano_ai_support_session::Command;

/// Which page of the indication shown the panel shows, and which it has told
/// the AI support session, whose voice reads it. The scene keeps it, and
/// starts it again for each phase.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct IndicationPaging {
    /// The first being 0.
    pub(crate) page_index: usize,
    /// The last `ShowIndicationPage` sent, `None` until the panel has told
    /// it a page. The page is told again when anything of it changes: the
    /// pages are cut again when the tallest box changes, with the screen.
    pub(crate) told_page_command: Option<Command>,
}
