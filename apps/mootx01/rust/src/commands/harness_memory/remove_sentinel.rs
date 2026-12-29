use super::*;

/// Remove the harness-memory governance block from `content` (idempotent).
///
/// Strips everything between (and including) the sentinel markers. Content
/// outside the block is preserved exactly.
pub fn remove_sentinel(content: &str) -> String {
    let Some(begin_pos) = content.find(SENTINEL_BEGIN) else {
        return content.to_string(); // not present — no-op
    };
    let end_marker = content[begin_pos..]
        .find(SENTINEL_END)
        .map(|p| p + begin_pos + SENTINEL_END.len());
    let after = match end_marker {
        Some(pos) => &content[pos..],
        None => "", // malformed (begin but no end): remove from begin to EOF
    };
    // Strip leading newlines that were inserted before the block.
    let before = content[..begin_pos].trim_end_matches('\n');
    let after = after.trim_start_matches('\n');
    if after.is_empty() {
        format!("{}\n", before)
    } else {
        format!("{}\n\n{}", before, after)
    }
}
