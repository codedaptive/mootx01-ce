//! `parse_standard_md_links`: the local `[text](path.md)` links of a body.

use crate::note_ir::WikiLink;

/// Extract standard markdown links `[text](path.md)` from a body.
///
/// Only matches local `.md` links (not `http://…`). Each parsed link carries:
/// - `target`: basename without `.md` (e.g. `"Alpha"`)
/// - `alias`: link text (e.g. `"My Note"`)
/// - `raw`: `"alias||path"` for round-trip reconstruction
///
/// Uses manual scanning to avoid a regex dependency.
pub(crate) fn parse_standard_md_links(body: &str) -> Vec<WikiLink> {
    let mut links: Vec<WikiLink> = Vec::new();
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Look for `[`.
        if chars[i] != '[' {
            i += 1;
            continue;
        }
        // Find closing `]`.
        let text_start = i + 1;
        let mut text_end = text_start;
        while text_end < chars.len() && chars[text_end] != ']' {
            text_end += 1;
        }
        if text_end >= chars.len() {
            i += 1;
            continue;
        }
        // Expect `(` immediately after `]`.
        if text_end + 1 >= chars.len() || chars[text_end + 1] != '(' {
            i += 1;
            continue;
        }
        // Find closing `)`.
        let path_start = text_end + 2;
        let mut path_end = path_start;
        while path_end < chars.len() && chars[path_end] != ')' {
            path_end += 1;
        }
        if path_end >= chars.len() {
            i += 1;
            continue;
        }

        let text: String = chars[text_start..text_end].iter().collect();
        let path: String = chars[path_start..path_end].iter().collect();

        // Skip external links.
        if !path.starts_with("http://") && !path.starts_with("https://") && path.ends_with(".md") {
            // Target = basename without .md.
            let basename = path.split('/').next_back().unwrap_or(&path);
            let target = basename.strip_suffix(".md").unwrap_or(basename).to_owned();
            // `raw` = "text||path" so round-trip reconstruction can distinguish
            // alias from path.
            let raw = format!("{}||{}", text, path);
            links.push(WikiLink::new(target, Some(text), raw));
        }

        i = path_end + 1;
    }
    links
}
