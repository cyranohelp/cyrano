/// A page of an indication, as the panel shows it: the only one of a short
/// indication.
pub(crate) struct IndicationPage {
    /// The page's part of the indication's detail, `None` when it has none.
    pub(crate) detail_page: Option<String>,
    /// The first being 0.
    pub(crate) page_index: usize,
    pub(crate) page_count: usize,
}
