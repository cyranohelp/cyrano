mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

pub(crate) use english::ENGLISH;
pub(crate) use french::FRENCH;
pub(crate) use german::GERMAN;
pub(crate) use italian::ITALIAN;
pub(crate) use lithuanian::LITHUANIAN;
pub(crate) use polish::POLISH;
pub(crate) use portuguese::PORTUGUESE;
pub(crate) use spanish::SPANISH;
/// The advanced page: the guidance instructions and the additional
/// instructions.
pub(crate) struct AdvancedPageText {
    pub(crate) title: &'static str,
    pub(crate) additional_instructions_label: &'static str,
    /// Under their field: what Cyrano does with them, and what to write.
    pub(crate) additional_instructions_note: &'static str,
    pub(crate) additional_instructions_load_problem: &'static str,
    /// When the configuration that says where they are could not be read.
    pub(crate) additional_instructions_location_problem: &'static str,
    pub(crate) guidance_instructions_label: &'static str,
    pub(crate) guidance_instructions_note: &'static str,
    pub(crate) guidance_instructions_load_problem: &'static str,
    pub(crate) restore_default: &'static str,
}
