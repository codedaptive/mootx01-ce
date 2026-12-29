use crate::core::merge::toml_basic_string;
use crate::core::same_windows_path::same_windows_path;

pub(super) fn repointed_command_line(
    line: &str,
    indent: &str,
    separator: char,
    old_exe: &str,
    new_exe: &str,
) -> Option<String> {
    let (key, value) = line.strip_prefix(indent)?.split_once(separator)?;
    if key.trim_end() != "command" {
        return None;
    }
    let raw = value.trim_start();
    let spacing = &value[..value.len() - raw.len()];
    let repointed = repointed_scalar(raw, old_exe, new_exe)?;
    Some(format!("{indent}{key}{separator}{spacing}{repointed}"))
}

fn repointed_scalar(raw: &str, old_exe: &str, new_exe: &str) -> Option<String> {
    let (quote, body, rest) = match raw.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let end = raw[1..].find(quote)? + 1;
            (quote.to_string(), &raw[1..end], &raw[end + 1..])
        }
        _ => {
            let body = raw[..raw.find(" #").unwrap_or(raw.len())].trim_end();
            (String::new(), body, &raw[body.len()..])
        }
    };
    let escaped = quote == "\"" && body.contains("\\\\");
    let path = if escaped { body.replace("\\\\", "\\") } else { body.to_string() };
    if !same_windows_path(&path, old_exe) {
        return None;
    }
    if quote == "\"" {
        return Some(format!("{}{rest}", toml_basic_string(new_exe)));
    }
    Some(format!("{quote}{new_exe}{quote}{rest}"))
}

#[cfg(test)]
#[path = "repointed_command_line_tests.rs"]
mod tests;
