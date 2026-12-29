use std::collections::{BTreeMap, HashMap};

use super::canonical_iso8601_from_mem_palace::canonical_iso8601_from_mem_palace;
use crate::note_ir::{Block, NoteIR, OccurredAt};

/// Pure mapping of one KG `entities` row → `NoteIR`.
pub(super) fn kg_entity_note(
    id: &str,
    name: &str,
    type_: Option<&str>,
    properties: Option<&str>,
    created_at: Option<&str>,
) -> NoteIR {
    let mut frontmatter = HashMap::from([("name".to_owned(), name.to_owned())]);
    if let Some(type_) = type_ {
        frontmatter.insert("type".to_owned(), type_.to_owned());
    }
    if let Some(properties) = properties {
        frontmatter.insert("properties".to_owned(), properties.to_owned());
    }
    if let Some(created_at) = created_at {
        frontmatter.insert("created_at".to_owned(), created_at.to_owned());
    }

    NoteIR {
        stable_source_key: id.to_owned(),
        // I-5: `name` is NOT NULL in the schema but "" is storable; the
        // id is the fallback. An empty or NULL id (read as "") is refused
        // and counted by the import, never written.
        body: vec![Block::markdown(if name.is_empty() { id } else { name })],
        frontmatter,
        links: Vec::new(),
        tags: Vec::new(),
        original_path: "knowledge_graph/entities".to_owned(),
        origin_date: created_at
            .and_then(canonical_iso8601_from_mem_palace)
            .map(OccurredAt::new),
        source: None,
        moot_id: None,
        facts: Vec::new(),
        path_components: vec!["knowledge_graph".to_owned(), "entities".to_owned()],
        scope: BTreeMap::new(),
        kind: "kg_entity".to_owned(),
    }
}
