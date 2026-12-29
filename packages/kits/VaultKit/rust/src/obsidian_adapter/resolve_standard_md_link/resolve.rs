//! `resolve_standard_md_link` and its private `slug`; named `resolve.rs`, not `resolve_standard_md_link.rs`, so the folder module does not repeat its own name (clippy `module_inception`).

use super::relative_md_path;
use crate::note_ir::WikiLink;
use crate::obsidian_adapter::parent_folder;
use std::collections::HashMap;

/// Compute the standard-md path string `alias.md` or `relpath/alias.md` for a link.
pub(in crate::obsidian_adapter) fn resolve_standard_md_link(
    source_key: &str,
    link: &WikiLink,
    key_by_name: &HashMap<String, String>,
) -> String {
    let target_name = &link.target;
    let default_key = slug(target_name);
    let target_key = key_by_name.get(target_name).map(String::as_str).unwrap_or(&default_key);
    let target_path = format!("{}.md", target_key);
    let source_folder = parent_folder(source_key);
    relative_md_path(&source_folder, &target_path)
}

/// Minimal slug for unresolved link targets.
fn slug(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c == ' ' { '-' } else { c })
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}
