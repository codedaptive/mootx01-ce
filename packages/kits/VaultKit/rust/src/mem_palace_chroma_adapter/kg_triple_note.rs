use std::collections::{BTreeMap, HashMap};

use super::canonical_iso8601_from_mem_palace::canonical_iso8601_from_mem_palace;
use super::kg_triple_row::KgTripleRow;
use crate::note_ir::{Block, FactIR, NoteIR, OccurredAt, SourceRef};

/// Pure mapping of one KG `triples` row → `NoteIR`.
pub(super) fn kg_triple_note(row: KgTripleRow) -> NoteIR {
    let mut frontmatter = HashMap::new();
    if let Some(v) = &row.source_closet {
        frontmatter.insert("source_closet".to_owned(), v.clone());
    }
    if let Some(v) = &row.source_file {
        frontmatter.insert("source_file".to_owned(), v.clone());
    }
    if let Some(v) = &row.source_drawer_id {
        frontmatter.insert("source_drawer_id".to_owned(), v.clone());
    }
    if let Some(v) = &row.adapter_name {
        frontmatter.insert("adapter_name".to_owned(), v.clone());
    }
    if let Some(v) = &row.extracted_at {
        frontmatter.insert("extracted_at".to_owned(), v.clone());
    }

    // valid_from/valid_to ride VERBATIM (MemPalace stores date-only
    // strings like "2026-04-27"); re-formatting a partial date would
    // invent precision the source never asserted.
    let fact = FactIR {
        subject: row.subject.clone(),
        predicate: row.predicate.clone(),
        object: row.object.clone(),
        valid_from: row.valid_from,
        valid_to: row.valid_to,
        confidence: row.confidence_text.as_deref().and_then(|s| s.parse().ok()),
    };

    NoteIR {
        stable_source_key: row.id,
        // The triple rendered as prose — the drawer content a recall can
        // match on. The structured truth is `facts[0]`.
        body: vec![Block::markdown(format!(
            "{} {} {}",
            row.subject, row.predicate, row.object
        ))],
        frontmatter,
        links: Vec::new(),
        tags: Vec::new(),
        original_path: "knowledge_graph/triples".to_owned(),
        origin_date: row
            .extracted_at
            .as_deref()
            .and_then(canonical_iso8601_from_mem_palace)
            .map(OccurredAt::new),
        source: row
            .source_file
            .map(|p| SourceRef::new(p, "", None, None)),
        moot_id: None,
        facts: vec![fact],
        path_components: vec!["knowledge_graph".to_owned(), "triples".to_owned()],
        scope: BTreeMap::new(),
        kind: "kg_triple".to_owned(),
    }
}
