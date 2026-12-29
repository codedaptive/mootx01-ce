use crate::process_model_runtime::JudgeLoadRefusal;

pub(super) fn judge_refusal(refusal: JudgeLoadRefusal) -> (&'static str, String) {
    match refusal {
        JudgeLoadRefusal::TemplateLibrary(reason) => ("selector package's template library", reason),
        JudgeLoadRefusal::JudgeLoad(error) => ("judge package", error.to_string()),
    }
}
