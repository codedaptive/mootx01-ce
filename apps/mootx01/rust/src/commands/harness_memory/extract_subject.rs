//! The subject line the estate files a harness memory file under.

use crate::grapheme_prefix::grapheme_prefix;

/// Generate a subject line for estate filing from file content.
///
/// Returns the first non-blank, non-heading (`#`) line of `content`, trimmed
/// and truncated to 120 extended grapheme clusters (Swift's `prefix(120)`
/// counts Characters). Falls back to the filename stem (dropping
/// `.md` extension) when the content contains only blank lines or headings.
/// The 120-cluster cap matches the estate's subject length contract.
pub fn extract_subject(content: &str, filename: &str) -> String {
    if let Some(line) = content.lines().find(|l| {
        let trimmed = l.trim();
        !trimmed.is_empty() && !trimmed.starts_with('#')
    }) {
        let trimmed = line.trim();
        return grapheme_prefix(trimmed, 120).to_string();
    }
    // Fallback: filename stem when content is all headings or blank lines.
    let stem = filename.strip_suffix(".md").unwrap_or(filename);
    grapheme_prefix(stem, 120).to_string()
}

#[cfg(test)]
#[path = "extract_subject_tests.rs"]
mod tests;
