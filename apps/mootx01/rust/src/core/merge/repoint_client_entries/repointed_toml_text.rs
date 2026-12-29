use super::repointed_command_line::repointed_command_line;

pub(super) fn repointed_toml_text(text: &str, server_name: &str, old_exe: &str, new_exe: &str) -> Option<String> {
    let header = format!("[mcp_servers.{server_name}]");
    let mut in_table = false;
    let mut changed = false;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                in_table = trimmed == header;
                return line.to_string();
            }
            let indent = &line[..line.len() - line.trim_start().len()];
            match in_table.then(|| repointed_command_line(line, indent, '=', old_exe, new_exe)).flatten() {
                Some(repointed) => {
                    changed = true;
                    repointed
                }
                None => line.to_string(),
            }
        })
        .collect();
    changed.then(|| lines.join("\n"))
}

#[cfg(test)]
#[path = "repointed_toml_text_tests.rs"]
mod tests;
