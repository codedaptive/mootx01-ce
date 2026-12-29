use std::collections::HashMap;
use std::path::Path;

// ---------------------------------------------------------------------------
// Dataset round-trip helpers
// ---------------------------------------------------------------------------

/// Parse flat YAML frontmatter from a Markdown note content string.
///
/// Expects the standard ObsidianAdapter format:
/// ```text
/// ---
/// key: value
/// anotherKey: "quoted value"
/// ---
/// body here…
/// ```
/// Handles only the flat key-value subset that `DrawerMapping` writes.
/// Quoted string values have surrounding `"` stripped. Returns an empty map
/// when no valid `---…---` block is found.
fn parse_vault_frontmatter(content: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    // Strip UTF-8 BOM if present.
    let content = content.trim_start_matches('\u{FEFF}');
    let mut lines = content.lines();
    // First non-empty line must be the opening "---".
    let first = lines.by_ref().find(|l| !l.trim().is_empty());
    if first.map(|l| l.trim()) != Some("---") {
        return out;
    }
    for line in lines {
        let trimmed = line.trim();
        if trimmed == "---" {
            break; // Closing delimiter — frontmatter is complete.
        }
        if let Some(colon_pos) = trimmed.find(':') {
            let key = trimmed[..colon_pos].trim().to_string();
            let value_raw = trimmed[colon_pos + 1..].trim();
            // Strip surrounding double-quotes (Obsidian YAML string syntax).
            let value = if value_raw.starts_with('"')
                && value_raw.ends_with('"')
                && value_raw.len() >= 2
            {
                value_raw[1..value_raw.len() - 1].to_string()
            } else {
                value_raw.to_string()
            };
            if !key.is_empty() {
                out.insert(key, value);
            }
        }
    }
    out
}

/// Extract the note body from a Markdown note — the text after the closing
/// `---` frontmatter delimiter. Returns an empty string when the frontmatter
/// block is unclosed or the file has no frontmatter.
fn extract_md_body(content: &str) -> String {
    let content = content.trim_start_matches('\u{FEFF}');
    let mut lines = content.lines().peekable();
    // Find the opening "---".
    if lines.by_ref().find(|l| l.trim() == "---").is_none() {
        // No frontmatter — entire content is the body.
        return content.to_string();
    }
    // Find the closing "---".
    let mut after_close = false;
    let mut rest_lines: Vec<&str> = Vec::new();
    for line in lines {
        if !after_close {
            if line.trim() == "---" {
                after_close = true;
            }
        } else {
            rest_lines.push(line);
        }
    }
    if after_close {
        rest_lines.join("\n")
    } else {
        String::new() // Unclosed frontmatter.
    }
}

/// Scan a vault directory for dataset handle notes (`contentKind: 7` in frontmatter).
///
/// Returns `Vec<(vault_relative_path, frontmatter, note_body)>`. Skips hidden
/// directories and files (same rule as `collect_and_hash`). Skips OKF nav files.
/// Errors from individual files are logged and skipped; only directory read
/// errors propagate.
pub(super) fn scan_dataset_notes(
    vault_path: &Path,
) -> Result<Vec<(String, HashMap<String, String>, String)>, String> {
    let mut out = Vec::new();
    scan_dataset_notes_dir(vault_path, vault_path, &mut out)?;
    Ok(out)
}

fn scan_dataset_notes_dir(
    dir: &Path,
    vault_root: &Path,
    out: &mut Vec<(String, HashMap<String, String>, String)>,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("scan_dataset_notes: read_dir error: {}", e)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| format!("scan_dataset_notes: entry error: {}", e))?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Skip hidden files and directories — matches `collect_and_hash`.
        if name_str.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|e| format!("scan_dataset_notes: file_type error: {}", e))?;
        if file_type.is_dir() {
            scan_dataset_notes_dir(&path, vault_root, out)?;
        } else if file_type.is_file() && name_str.ends_with(".md") {
            // Skip OKF navigation files — mirrors `collect_and_hash`.
            let stem = name_str.trim_end_matches(".md");
            if stem == "index" || stem == "log" {
                continue;
            }
            // Read content; skip if unreadable (broken notes are not fatal).
            let content = match std::fs::read_to_string(&path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let frontmatter = parse_vault_frontmatter(&content);
            // ContentKind::Dataset raw value = 7.
            if frontmatter.get("contentKind").map(|s| s.as_str()) == Some("7") {
                let body = extract_md_body(&content);
                let rel = path
                    .strip_prefix(vault_root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, frontmatter, body));
            }
        }
    }
    Ok(())
}
