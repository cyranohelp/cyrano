/// The names of the keys that the shortcut may take beyond those of a
/// standard keyboard, as a laptop's or a multimedia keyboard's key that opens
/// an application: the key cap shows them in place of their W3C code.
pub(crate) struct SpecialKeyNames {
    /// `LaunchApp2`.
    pub(crate) calculator: &'static str,
    /// `LaunchMail`.
    pub(crate) mail: &'static str,
    /// `LaunchApp1`, which opens the file manager.
    pub(crate) computer: &'static str,
    /// `MediaSelect`, which opens the media player.
    pub(crate) media: &'static str,
    /// `BrowserHome`.
    pub(crate) home_page: &'static str,
    /// `BrowserSearch`.
    pub(crate) search: &'static str,
    /// `BrowserFavorites`.
    pub(crate) favourites: &'static str,
}

impl SpecialKeyNames {
    /// The name of the key of `code_name`, or `None` for a key that is not
    /// one of them.
    pub(crate) fn name(&self, code_name: &str) -> Option<&'static str> {
        match code_name {
            "LaunchApp2" => Some(self.calculator),
            "LaunchMail" => Some(self.mail),
            "LaunchApp1" => Some(self.computer),
            "MediaSelect" => Some(self.media),
            "BrowserHome" => Some(self.home_page),
            "BrowserSearch" => Some(self.search),
            "BrowserFavorites" => Some(self.favourites),
            _other_code_name => None,
        }
    }
}
