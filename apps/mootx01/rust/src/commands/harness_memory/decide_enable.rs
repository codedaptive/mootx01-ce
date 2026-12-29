use std::io::BufRead;

use super::enable_decision::EnableDecision;
use super::enable_summary::enable_summary;
use super::*;
use crate::commands::read_answer_line::read_answer_line;
use crate::core::prompt_answer::PromptAnswer;

pub(super) fn decide_enable(
    read: impl FnOnce() -> Result<Value, String>,
    yes: bool,
    hook_path: &Path,
    mut input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<EnableDecision, String> {
    let current = read()?;
    emit(out, &enable_summary(hook_path))?;
    if yes {
        return Ok(EnableDecision::Proceed(current));
    }
    emit(out, "Proceed? [y/N] ")?;
    if PromptAnswer::yes_no(&read_answer_line(&mut input)) == PromptAnswer::Yes {
        return Ok(EnableDecision::Proceed(current));
    }
    emit(out, "Cancelled — no changes made.\n")?;
    Ok(EnableDecision::Cancelled)
}

fn emit(out: &mut dyn Write, text: &str) -> Result<(), String> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|e| format!("write output: {e}"))
}
