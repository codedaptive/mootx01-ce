use super::*;

/// Append the harness-memory governance block to `content` (idempotent).
///
/// If the sentinel block is already present, the content is returned unchanged
/// so calling `install_sentinel` twice is safe.
pub fn install_sentinel(content: &str) -> String {
    if has_sentinel(content) {
        return content.to_string();
    }
    // Ensure exactly one blank line between existing content and our block.
    let base = content.trim_end_matches('\n');
    format!(
        "{}\n\n{}\n{}{}\n",
        base, SENTINEL_BEGIN, SENTINEL_CONTENT, SENTINEL_END
    )
}
