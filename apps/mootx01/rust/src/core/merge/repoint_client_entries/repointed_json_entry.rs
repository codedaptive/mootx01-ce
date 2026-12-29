use serde_json::Value;

use crate::core::same_windows_path::same_windows_path;

pub(super) fn repointed_json_entry(entry: &Value, old_exe: &str, new_exe: &str) -> Option<Value> {
    let mut repointed = entry.clone();
    let command = match repointed.get_mut("command")? {
        Value::Array(parts) => parts.first_mut()?,
        command => command,
    };
    if !command.as_str().is_some_and(|path| same_windows_path(path, old_exe)) {
        return None;
    }
    *command = Value::String(new_exe.to_string());
    Some(repointed)
}

#[cfg(test)]
#[path = "repointed_json_entry_tests.rs"]
mod tests;
