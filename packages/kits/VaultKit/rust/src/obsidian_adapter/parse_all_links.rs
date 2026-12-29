//! `parse_all_links`: wikilinks and standard-md links of a body, deduplicated.

use super::{parse_standard_md_links, parse_wiki_links};
use crate::note_ir::WikiLink;

/// Parse both wikilinks `[[Target]]` / `[[Target|Alias]]` and standard-md
/// links `[text](path.md)` from a body, returning a unified `Vec<WikiLink>`
/// with duplicates removed (by `raw` field).
pub(crate) fn parse_all_links(body: &str) -> Vec<WikiLink> {
    let mut links: Vec<WikiLink> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for link in parse_wiki_links(body) {
        if seen.insert(link.raw.clone()) {
            links.push(link);
        }
    }
    for link in parse_standard_md_links(body) {
        if seen.insert(link.raw.clone()) {
            links.push(link);
        }
    }

    links
}
