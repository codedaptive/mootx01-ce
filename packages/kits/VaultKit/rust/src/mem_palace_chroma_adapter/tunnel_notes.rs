use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::Deserialize;

use super::canonical_iso8601_from_mem_palace::canonical_iso8601_from_mem_palace;
use super::file_byte_count::file_byte_count;
use super::mem_palace_import_budget::MemPalaceImportBudget;
use crate::error::VaultKitError;
use crate::note_ir::{Block, NoteIR, OccurredAt, WikiLink};

// MARK: - Store 2: tunnels.json

/// One tunnel endpoint as MemPalace `palace_graph.py` writes it.
#[derive(Debug, Deserialize)]
struct TunnelEndpoint {
    wing: String,
    room: String,
}

/// One tunnel record as MemPalace `palace_graph.py` writes it.
#[derive(Debug, Deserialize)]
struct TunnelRecord {
    id: String,
    source: TunnelEndpoint,
    target: TunnelEndpoint,
    label: Option<String>,
    created_at: Option<String>,
}

/// Read `tunnels.json` into one note per tunnel. A missing file is the
/// empty list (MemPalace semantics); a present-but-malformed file errors
/// — silently dropping links would violate full fidelity.
///
/// The size is taken from the filesystem and charged to the budget BEFORE
/// the file is opened, so an oversized `tunnels.json` is rejected without
/// ever being read into memory.
pub(super) fn tunnel_notes(
    json_path: &Path,
    budget: &mut MemPalaceImportBudget,
) -> Result<Vec<NoteIR>, VaultKitError> {
    if !json_path.exists() {
        return Ok(Vec::new());
    }
    budget.charge_tunnels_file(file_byte_count(json_path), json_path)?;
    let data = std::fs::read(json_path)?;
    let records: Vec<TunnelRecord> = serde_json::from_slice(&data).map_err(|e| {
        VaultKitError::AdapterError(format!(
            "tunnels.json is malformed at {}: {e}",
            json_path.display()
        ))
    })?;
    Ok(records.iter().map(tunnel_note).collect())
}

/// Pure mapping of one tunnel record → `NoteIR`.
fn tunnel_note(record: &TunnelRecord) -> NoteIR {
    let target_ref = format!("{}/{}", record.target.wing, record.target.room);
    let source_ref = format!("{}/{}", record.source.wing, record.source.room);
    let label = record.label.clone().unwrap_or_default();
    // I-5: body must be non-empty; an unlabeled tunnel renders its
    // endpoints. The same fallback rides the wikilink's `raw` so the
    // substrate tunnel label is never empty either.
    let text = if label.is_empty() {
        format!("{source_ref} -> {target_ref}")
    } else {
        label
    };

    let mut frontmatter = HashMap::from([
        ("source_wing".to_owned(), record.source.wing.clone()),
        ("source_room".to_owned(), record.source.room.clone()),
        ("target_wing".to_owned(), record.target.wing.clone()),
        ("target_room".to_owned(), record.target.room.clone()),
    ]);
    if let Some(created_at) = &record.created_at {
        frontmatter.insert("created_at".to_owned(), created_at.clone());
    }

    NoteIR {
        stable_source_key: record.id.clone(),
        body: vec![Block::markdown(text.clone())],
        frontmatter,
        links: vec![WikiLink::new(target_ref, None, text)],
        tags: Vec::new(),
        original_path: source_ref,
        origin_date: record
            .created_at
            .as_deref()
            .and_then(canonical_iso8601_from_mem_palace)
            .map(OccurredAt::new),
        source: None,
        moot_id: None,
        facts: Vec::new(),
        path_components: vec![record.source.wing.clone(), record.source.room.clone()],
        scope: BTreeMap::new(),
        kind: "tunnel".to_owned(),
    }
}
