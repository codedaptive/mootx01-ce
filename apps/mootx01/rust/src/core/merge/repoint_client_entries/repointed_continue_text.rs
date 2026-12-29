use super::repointed_command_line::repointed_command_line;

pub(super) fn repointed_continue_text(text: &str, old_exe: &str, new_exe: &str) -> Option<String> {
    let mut changed = false;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let repointed = repointed_command_line(line, "", ':', old_exe, new_exe);
            changed |= repointed.is_some();
            repointed.unwrap_or_else(|| line.to_string())
        })
        .collect();
    changed.then(|| lines.join("\n"))
}

#[cfg(test)]
#[path = "repointed_continue_text_tests.rs"]
mod tests;
