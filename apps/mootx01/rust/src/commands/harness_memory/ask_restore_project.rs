use super::*;
use crate::commands::read_answer_line::read_answer_line;
use crate::core::prompt_answer::PromptAnswer;
use std::io::BufRead;

pub(super) fn ask_restore_project(
    slug: &str,
    count: usize,
    answers: &mut impl BufRead,
    out: &mut impl Write,
) -> bool {
    write!(out, "  Restore {count} memory file(s) to project '{slug}'? [y/N] ").ok();
    out.flush().ok();
    if PromptAnswer::yes_no(&read_answer_line(answers)) == PromptAnswer::Yes {
        return true;
    }
    writeln!(out, "  Skipped '{slug}'").ok();
    false
}
