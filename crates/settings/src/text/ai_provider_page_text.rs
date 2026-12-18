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
/// The AI provider page: the choice, the provider keys, and the account for Cyrano.
pub(crate) struct AiProviderPageText {
    pub(crate) title: &'static str,
    pub(crate) provider_label: &'static str,
    pub(crate) provider_cyrano: &'static str,
    pub(crate) provider_openai: &'static str,
    pub(crate) provider_gemini: &'static str,
    pub(crate) provider_key_label: &'static str,
    pub(crate) provider_key_load_problem: &'static str,
    pub(crate) provider_key_checking: &'static str,
    pub(crate) provider_key_accepted: &'static str,
    pub(crate) provider_key_refused: &'static str,
    pub(crate) provider_key_unknown: &'static str,
    /// The link to the provider's page where keys are made.
    pub(crate) provider_key_help: &'static str,
    pub(crate) sign_in: &'static str,
    pub(crate) sign_in_hint: &'static str,
    pub(crate) sign_in_waiting: &'static str,
    pub(crate) sign_in_failed: &'static str,
    pub(crate) sign_out: &'static str,
    pub(crate) checking_account: &'static str,
    pub(crate) email_label: &'static str,
    pub(crate) plan_label: &'static str,
    pub(crate) plan_none: &'static str,
    pub(crate) plan_beta: &'static str,
    pub(crate) usage_label: &'static str,
    /// `{percent}` stands for the share used, from 0 to 100.
    pub(crate) usage_template: &'static str,
    pub(crate) no_plan_hint: &'static str,
    pub(crate) allowance_used_up_hint: &'static str,
    pub(crate) invitation_label: &'static str,
    pub(crate) redeem: &'static str,
    pub(crate) unknown_invitation: &'static str,
    pub(crate) unreachable: &'static str,
    pub(crate) desktop_app_outdated: &'static str,
    pub(crate) try_again: &'static str,
}
