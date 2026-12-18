use crate::eval_cases::EvalCase;

/// The cases of one file of `cases/`, named after it.
pub(crate) struct Eval {
    pub(crate) name: String,
    pub(crate) cases: Vec<EvalCase>,
}
