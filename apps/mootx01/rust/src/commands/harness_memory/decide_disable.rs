use super::*;
use crate::commands::read_answer_line::read_answer_line;
use crate::core::prompt_answer::PromptAnswer;
use std::io::BufRead;

pub(super) fn decide_disable(
    read: impl FnOnce() -> Result<Value, String>,
    hook_path: &str,
    yes: bool,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<DisableDecision, String> {
    let settings = read()?;
    if !hook_entry_present(&settings, hook_path) {
        let _ = writeln!(out, "Harness Memory Mode is not currently enabled — nothing to disable.");
        return Ok(DisableDecision::NotEnabled);
    }
    if yes {
        return Ok(DisableDecision::Proceed(settings));
    }
    let _ = write!(out, "Disable Harness Memory Mode and restore auto-memory? [y/N] ");
    let _ = out.flush();
    if PromptAnswer::yes_no(&read_answer_line(&mut &mut *input)) != PromptAnswer::Yes {
        let _ = writeln!(out, "Cancelled — no changes made.");
        return Ok(DisableDecision::Cancelled);
    }
    Ok(DisableDecision::Proceed(settings))
}
