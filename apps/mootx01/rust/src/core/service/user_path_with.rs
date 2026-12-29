use std::path::Path;

use crate::core::same_windows_path::same_windows_path;

pub fn user_path_with(path_value: &str, old_entries: &[&str], new_dir: &Path) -> String {
    let new = new_dir.display().to_string();
    let is_old = |entry: &str| old_entries.iter().any(|old| same_windows_path(entry, old));
    let entries: Vec<&str> = path_value.split(';').filter(|entry| !entry.is_empty()).collect();
    let present = entries.iter().find(|entry| same_windows_path(entry, &new)).copied();
    let replaced = entries.iter().any(|entry| is_old(entry));
    let new_entry = present.map_or(new.clone(), str::to_string);
    let mut result: Vec<String> = Vec::with_capacity(entries.len() + 1);
    let mut placed = false;
    for entry in entries {
        if is_old(entry) {
            if !placed { result.push(new_entry.clone()); }
            placed = true;
        } else if !replaced || !same_windows_path(entry, &new) {
            result.push(entry.to_string());
        }
    }
    if present.is_none() && !replaced { result.push(new_entry); }
    result.join(";")
}

#[cfg(test)]
#[path = "user_path_with_tests.rs"]
mod tests;
