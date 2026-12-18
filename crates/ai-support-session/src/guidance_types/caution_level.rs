/// How much care a step or an indication deserves, as a caution's level: the
/// highest level that applies wins. Most steps and indications carry no
/// caution at all. A caution is a look and a wording: the step's or the
/// indication's detail says why, and the user's click on a step's target is
/// his decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CautionLevel {
    /// The click does something the user should mean, though nothing looks
    /// wrong: it pays, deletes something for good, sends personal data or
    /// installs a program.
    Confirm,
    /// The action is one that scams rely on, even on a genuine page: remote
    /// access, reading out a code, a transfer to a new payee, a system
    /// permission.
    Danger,
    /// The screen shows the signs of a scam, such as a fake virus warning
    /// with a phone number, or a page that pretends to be a bank.
    Scam,
}
