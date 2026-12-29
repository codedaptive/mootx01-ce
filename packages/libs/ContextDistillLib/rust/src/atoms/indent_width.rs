//! `indent_width`: the indent width of a line.

/// Compute the leading indent width of `line` in spaces (tab = 4 spaces).
pub fn indent_width(line: &str) -> usize {
    let stripped = line.trim_start_matches(|c| c == ' ' || c == '\t');
    let prefix_len = line.len() - stripped.len();
    let prefix = &line[..prefix_len];
    prefix.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}
