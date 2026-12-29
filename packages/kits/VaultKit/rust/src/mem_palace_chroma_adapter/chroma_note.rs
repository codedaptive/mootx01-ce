use std::collections::{BTreeMap, HashMap};

use super::canonical_iso8601_from_mem_palace::canonical_iso8601_from_mem_palace;
use crate::note_ir::{Block, FactIR, NoteIR, OccurredAt, SourceRef};

/// Pure mapping of one chroma row → `NoteIR`. See the module header for the
/// complete field table.
pub(super) fn chroma_note(id: &str, metadata: HashMap<String, String>, is_closet: bool) -> NoteIR {
    // Placement: wing / hall / room in palace order; only present,
    // non-empty components ride.
    let path_components: Vec<String> = ["wing", "hall", "room"]
        .iter()
        .filter_map(|key| metadata.get(*key))
        .filter(|v| !v.is_empty())
        .cloned()
        .collect();

    // kind: collection membership first, then the diary discriminator,
    // then the plain-drawer default.
    let kind = if is_closet {
        "closet_summary"
    } else if metadata.get("type").map(String::as_str) == Some("diary_entry") {
        "diary_entry"
    } else {
        "drawer"
    };

    // Origin date: `filed_at` (full timestamp, every row) wins; the diary
    // `date` key (date-only) is the fallback. The verbatim strings stay in
    // frontmatter either way.
    let origin_date = metadata
        .get("filed_at")
        .and_then(|s| canonical_iso8601_from_mem_palace(s))
        .or_else(|| {
            metadata
                .get("date")
                .and_then(|s| canonical_iso8601_from_mem_palace(s))
        })
        .map(OccurredAt::new);

    // entities: semicolon-separated entity names → one mention fact per
    // entity, anchored to this row's stable key.
    let facts: Vec<FactIR> = metadata
        .get("entities")
        .map(String::as_str)
        .unwrap_or("")
        .split(';')
        .filter(|s| !s.is_empty())
        .map(|entity| FactIR::new(entity, "mentioned_in", id))
        .collect();

    // source_file → SourceRef (no content hash recorded by MemPalace).
    let source = metadata
        .get("source_file")
        .map(|p| SourceRef::new(p.clone(), "", None, None));

    // Frontmatter: every metadata key VERBATIM, except the document text,
    // whose home is the body.
    let mut frontmatter = metadata;
    let document = frontmatter.remove("chroma:document").unwrap_or_default();

    let original_path = path_components.join("/");
    NoteIR {
        stable_source_key: id.to_owned(),
        body: vec![Block::markdown(document)],
        frontmatter,
        links: Vec::new(),
        tags: Vec::new(),
        original_path,
        origin_date,
        source,
        moot_id: None,
        facts,
        path_components,
        scope: BTreeMap::new(),
        kind: kind.to_owned(),
    }
}
