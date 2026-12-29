use super::*;
use crate::commands::read_answer_line::read_answer_line;

/// Interactive confirmation for `db delete` without `--yes`.
pub(super) fn confirm_on_stdin() -> bool {
    print!("Type 'yes' to confirm: ");
    let _ = io::stdout().flush();
    let line = read_answer_line(&mut io::stdin().lock());
    line.trim().eq_ignore_ascii_case("yes")
}
