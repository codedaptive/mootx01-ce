//! `render`: one note to its on-disk Markdown text, with its private `render_link`.

use super::resolve_standard_md_link::resolve_standard_md_link;
use super::{okf_type, yaml_scalar_quote};
use crate::note_ir::{NoteIR, WikiLink};
use std::collections::HashMap;

// MARK: - Rendering

/// Render one note to its on-disk Markdown text.
///
/// In OKF mode (`pure_obsidian_links = false`):
/// - Injects `type:` frontmatter key (OKF required field).
/// - Injects `tags: [a, b, c]` frontmatter key when tags are present.
/// - Renders relationship links as standard-md `[alias](relpath.md)`.
///
/// In pure-Obsidian mode (`pure_obsidian_links = true`):
/// - Renders relationship links as `[[Target]]` / `[[Target|Alias]]`.
///
/// In both modes `type:` and frontmatter `tags:` are emitted.
pub fn render(
    note: &NoteIR,
    pure_obsidian_links: bool,
    key_by_name: &HashMap<String, String>,
) -> String {
    // Merge the note's own frontmatter with OKF-required injected keys.
    // Use a BTreeMap for deterministic key order (sorted output).
    let mut fm: std::collections::BTreeMap<String, String> = note
        .frontmatter
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    // OKF required field: `type:`. Derived from NoteIR.kind.
    // Existing `type:` frontmatter is preserved when the producer already set it.
    fm.entry("type".to_owned())
        .or_insert_with(|| okf_type(&note.kind));

    // Frontmatter tags array — OKF idiom. Emitted in addition to inline #tag tokens.
    // Format: `[a, b, c]` matching OKF/Obsidian YAML list convention.
    if !note.tags.is_empty() {
        fm.entry("tags".to_owned()).or_insert_with(|| {
            format!("[{}]", note.tags.join(", "))
        });
    }

    let mut out = String::new();
    if !fm.is_empty() {
        out.push_str("---\n");
        // BTreeMap iterates in sorted key order — deterministic.
        // Values are YAML-quoted to prevent injection: a room/wing name containing
        // '\nmoot_id: evil' would forge an additional structural frontmatter key
        // if emitted raw. yaml_scalar_quote wraps unsafe values in double-quoted
        // scalars so every value is contained to its own key.
        for (key, value) in &fm {
            out.push_str(&format!("{}: {}\n", key, yaml_scalar_quote(value)));
        }
        out.push_str("---\n");
    }

    let body = note.flattened_body();

    // Determine which links are missing from the body (need to be appended).
    let missing_links: Vec<&WikiLink> = if pure_obsidian_links {
        // Wikilink mode: links absent from body as [[raw]].
        note.links
            .iter()
            .filter(|link| !body.contains(&format!("[[{}]]", link.raw)))
            .collect()
    } else {
        // OKF mode: links absent both as [[wikilink]] and as [text](path).
        // Estate-origin notes have links in note.links but not in the body;
        // vault-origin notes carry wikilinks in body verbatim.
        note.links
            .iter()
            .filter(|link| {
                let wiki_present = body.contains(&format!("[[{}]]", link.raw));
                let md_target =
                    resolve_standard_md_link(&note.stable_source_key, link, key_by_name);
                let md_present = body.contains(&md_target);
                !wiki_present && !md_present
            })
            .collect()
    };

    if !missing_links.is_empty() {
        out.push_str(&body);
        // `body` is fully consumed above; no further reads needed.
        out.push_str("\n\n");
        let link_strs: Vec<String> = missing_links
            .iter()
            .map(|l| render_link(l, pure_obsidian_links, &note.stable_source_key, key_by_name))
            .collect();
        out.push_str(&link_strs.join(" "));
        let missing_tags: Vec<&str> = note
            .tags
            .iter()
            .filter(|t| !out.contains(&format!("#{t}")))
            .map(String::as_str)
            .collect();
        if !missing_tags.is_empty() {
            out.push_str("\n\n");
            let tag_strs: Vec<String> = missing_tags.iter().map(|t| format!("#{t}")).collect();
            out.push_str(&tag_strs.join(" "));
        }
        return out;
    }

    // No links to append; still append any tags missing from the body.
    out.push_str(&body);
    let missing_tags: Vec<&str> = note
        .tags
        .iter()
        .filter(|t| !body.contains(&format!("#{t}")))
        .map(String::as_str)
        .collect();
    if !missing_tags.is_empty() {
        out.push_str("\n\n");
        let tag_strs: Vec<String> = missing_tags.iter().map(|t| format!("#{t}")).collect();
        out.push_str(&tag_strs.join(" "));
    }
    out
}

/// Render a single WikiLink as either a wikilink or a standard-md link.
fn render_link(
    link: &WikiLink,
    pure_obsidian_links: bool,
    source_key: &str,
    key_by_name: &HashMap<String, String>,
) -> String {
    if pure_obsidian_links {
        format!("[[{}]]", link.raw)
    } else {
        let label = link.alias.as_deref().unwrap_or(&link.target);
        let path = resolve_standard_md_link(source_key, link, key_by_name);
        format!("[{label}]({path})")
    }
}
