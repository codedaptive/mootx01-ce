//! `parse_wiki_links`: the `[[Target]]` / `[[Target|Alias]]` links of a body.

use crate::note_ir::WikiLink;

/// Extract wikilinks `[[Target]]` / `[[Target|Alias]]` from a body.
/// Uses manual scanning to avoid a regex dependency (zero external deps).
pub(crate) fn parse_wiki_links(body: &str) -> Vec<WikiLink> {
    let mut links: Vec<WikiLink> = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            // Find closing `]]`.
            if let Some(close) = body[i + 2..].find("]]") {
                let inner = &body[i + 2..i + 2 + close];
                if let Some(pipe) = inner.find('|') {
                    let target = inner[..pipe].to_owned();
                    let alias = inner[pipe + 1..].to_owned();
                    links.push(WikiLink::new(target, Some(alias), inner));
                } else {
                    links.push(WikiLink::new(inner, None, inner));
                }
                i += 2 + close + 2; // skip past `]]`
                continue;
            }
        }
        // Advance by one UTF-8 character (not one byte).
        i += body[i..].chars().next().map_or(1, |c| c.len_utf8());
    }
    links
}
