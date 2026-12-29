use super::*;

/// Strip the line `  <key>: <value>` that `front_matter_inject_field` placed
/// in a file's front matter.
///
/// Returns `(Some(value), body)` with `body` byte-identical to the content
/// that was injected, or `(None, content unchanged)` when no such line is
/// present. Other `metadata:` entries (for example a `moot_memory_id` line
/// next to a `moot_generated_index` line) are left in place. Line-based,
/// `\n` only:
///   - find the first line inside the block that starts with `  <key>: `;
///     the trimmed remainder is the value; remove the line;
///   - if the line immediately before it is `metadata:` and the line now in
///     its place is not indented by two spaces (or the block ends there),
///     remove that `metadata:` line too;
///   - if the block is then empty, remove both fences.
pub fn front_matter_strip_field(content: &str, key: &str) -> (Option<String>, String) {
    let unchanged = || (None, content.to_string());
    let Some(rest) = content.strip_prefix("---\n") else {
        return unchanged();
    };
    let lines: Vec<&str> = rest.split('\n').collect();
    let Some(close) = lines.iter().position(|l| *l == "---") else {
        return unchanged();
    };
    let id_prefix = format!("  {key}: ");
    let mut block: Vec<&str> = lines[..close].to_vec();
    let Some(idx) = block.iter().position(|l| l.starts_with(&id_prefix)) else {
        return unchanged();
    };
    let id = block[idx][id_prefix.len()..].trim().to_string();
    block.remove(idx);
    if idx > 0 && block[idx - 1] == "metadata:" {
        let next_indented = block.get(idx).map(|l| l.starts_with("  ")).unwrap_or(false);
        if !next_indented {
            block.remove(idx - 1);
        }
    }
    // Everything from the closing fence on, byte-exact ("---\n<body>", or a
    // bare "---" when the fence ends the file).
    let fence_and_body = &rest[line_offset(rest, close)..];
    if block.is_empty() {
        let body = fence_and_body.strip_prefix("---\n").unwrap_or("");
        return (Some(id), body.to_string());
    }
    let mut out = String::from("---\n");
    for line in &block {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(fence_and_body);
    (Some(id), out)
}
