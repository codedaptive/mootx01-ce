//! commands/required_models/parse.rs — parse the list's text, with the checks only it uses.

use super::{Package, Pin};

fn is_hex64(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A relative path with no empty, `.` or `..` component, no leading `/`, and
/// no `\\` or `:` (a Windows separator or drive), on every platform.
fn is_safe_relative_path(text: &str) -> bool {
    !text.is_empty() && !text.starts_with('/') && !text.contains('\\') && !text.contains(':') && text.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

/// Parse the list's text: `#` lines and blank lines are skipped, every other
/// line is six tab-separated columns (see the list's header).
pub fn parse(text: &str) -> Result<Vec<Package>, String> {
    let mut packages = Vec::new();
    for (index, line) in text.split('\n').enumerate() {
        if line.trim().is_empty() || line.starts_with('#') { continue; }
        let number = index + 1;
        let columns: Vec<&str> = line.split('\t').collect();
        if columns.len() != 6 {
            return Err(format!("required-model list line {number}: expected 6 tab-separated columns, found {}", columns.len()));
        }
        if columns[1] != "apple" && columns[1] != "linux" {
            return Err(format!("required-model list line {number}: platform {} is not apple or linux", columns[1]));
        }
        if !is_hex64(columns[4]) {
            return Err(format!("required-model list line {number}: the asset sha256 is not 64 lowercase hex"));
        }
        let mut pins = Vec::new();
        for field in columns[5].split(',').filter(|f| !f.is_empty()) {
            let Some((path, value)) = field.split_once('=') else {
                return Err(format!("required-model list line {number}: pin {field} is not path=sha256"));
            };
            if !is_safe_relative_path(path) {
                return Err(format!("required-model list line {number}: pin {field} is not path=sha256"));
            }
            let (is_directory, digest) = match value.strip_prefix("dir:") { Some(d) => (true, d), None => (false, value) };
            if !is_hex64(digest) {
                return Err(format!("required-model list line {number}: pin {path} has no 64-hex digest"));
            }
            pins.push(Pin { path: path.to_string(), sha256: digest.to_string(), is_directory });
        }
        if pins.is_empty() || !is_safe_relative_path(columns[0]) {
            return Err(format!("required-model list line {number}: no pins, or an unsafe model id"));
        }
        packages.push(Package {
            id: columns[0].to_string(), platform: columns[1].to_string(), release_tag: columns[2].to_string(),
            asset: columns[3].to_string(), sha256: columns[4].to_string(), pins,
        });
    }
    Ok(packages)
}
