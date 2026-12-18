use std::collections::HashMap;
use std::path::Path;

use crate::eval_cases::CaseScreenshot;
use crate::eval_cases::Eval;
use crate::eval_cases::EvalCase;

/// The evals, from `cases/<eval>.json`, in the order of
/// `eval_names`, or of all evals by name; and the screenshots that they
/// play on. Only the cases whose name contains `case_filter` are kept.
pub(crate) fn load_eval_cases(
    crate_directory: &Path,
    eval_names: Option<&[String]>,
    case_filter: Option<&str>,
) -> Result<(Vec<Eval>, HashMap<String, CaseScreenshot>), String> {
    let cases_directory = crate_directory.join("cases");
    let screenshots_directory = crate_directory.join("screenshots");
    let eval_names = match eval_names {
        Some(eval_names) => eval_names.to_vec(),
        None => all_eval_names(&cases_directory)?,
    };
    let mut evals = Vec::new();
    let mut screenshots = HashMap::new();
    for eval_name in eval_names {
        let cases_path = cases_directory.join(format!("{eval_name}.json"));
        let cases_text =
            std::fs::read_to_string(&cases_path).map_err(|error| format!("{}: {error}", cases_path.display()))?;
        let cases: Vec<EvalCase> =
            serde_json::from_str(&cases_text).map_err(|error| format!("{}: {error}", cases_path.display()))?;
        let cases: Vec<EvalCase> = cases
            .into_iter()
            .filter(|eval_case| case_filter.is_none_or(|case_filter| eval_case.name.contains(case_filter)))
            .collect();
        for eval_case in &cases {
            for case_turn in &eval_case.turns {
                if !screenshots.contains_key(&case_turn.screenshot) {
                    let case_screenshot = CaseScreenshot::load(&screenshots_directory, &case_turn.screenshot)?;
                    screenshots.insert(case_turn.screenshot.clone(), case_screenshot);
                }
            }
            eval_case.check(&screenshots)?;
        }
        if !cases.is_empty() {
            evals.push(Eval { name: eval_name, cases });
        }
    }
    Ok((evals, screenshots))
}

fn all_eval_names(cases_directory: &Path) -> Result<Vec<String>, String> {
    let describe = |error: std::io::Error| format!("{}: {error}", cases_directory.display());
    let mut eval_names = Vec::new();
    for entry in std::fs::read_dir(cases_directory).map_err(describe)? {
        let path = entry.map_err(describe)?.path();
        if path.extension().is_some_and(|extension| extension == "json")
            && let Some(file_stem) = path.file_stem()
        {
            eval_names.push(file_stem.to_string_lossy().into_owned());
        }
    }
    eval_names.sort();
    Ok(eval_names)
}
