/// A language the desktop app speaks: its own, in which it shows everything, or
/// the one a request was said in, in which it then guides and speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Italian,
    English,
    Lithuanian,
    Spanish,
    French,
    German,
    Portuguese,
    Polish,
}

impl Language {
    pub const ALL: [Language; 8] = [
        Language::Italian,
        Language::English,
        Language::Lithuanian,
        Language::Spanish,
        Language::French,
        Language::German,
        Language::Portuguese,
        Language::Polish,
    ];
}
