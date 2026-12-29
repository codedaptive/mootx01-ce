use super::repointed_command_line::repointed_command_line;

pub(super) fn repointed_hermes_text(text: &str, server_name: &str, old_exe: &str, new_exe: &str) -> Option<String> {
    let entry_header = format!("  {server_name}:");
    let mut in_section = false;
    let mut in_entry = false;
    let mut changed = false;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            if !line.trim().is_empty() && !line.starts_with([' ', '#']) {
                in_section = line.starts_with("mcp_servers:");
                in_entry = false;
            } else if !line.starts_with("   ") && line.starts_with("  ") {
                in_entry = line.trim_end() == entry_header;
            }
            let repointed = (in_section && in_entry)
                .then(|| repointed_command_line(line, "    ", ':', old_exe, new_exe))
                .flatten();
            changed |= repointed.is_some();
            repointed.unwrap_or_else(|| line.to_string())
        })
        .collect();
    changed.then(|| lines.join("\n"))
}

#[cfg(test)]
#[path = "repointed_hermes_text_tests.rs"]
mod tests;
