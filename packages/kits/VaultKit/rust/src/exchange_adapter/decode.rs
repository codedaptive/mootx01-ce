//! `ExchangeAdapter::decode`: exchange export bytes to an `ExchangeExport`, with its wire structs and path check.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{ExchangeAdapter, ExchangeExport};
use crate::error::VaultKitError;
use crate::note_ir::{Block, FactIR, NoteIR};

/// The export's top-level JSON object. Strict on `name` + `entries`.
#[derive(Deserialize)]
struct ExportPayload {
    name: String,
    entries: Vec<ExportEntry>,
}

/// One export entry. `id` and `content` are required; every other key is
/// optional and lands its `NoteIR` default when absent. `facts` decodes
/// directly as `Vec<FactIR>` — the IR fact shape IS the boundary
/// contract, so no separate wire struct is needed.
#[derive(Deserialize)]
struct ExportEntry {
    id: String,
    content: String,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(default)]
    facts: Option<Vec<FactIR>>,
    #[serde(rename = "pathComponents", default)]
    path_components: Option<Vec<String>>,
    #[serde(default)]
    scope: Option<BTreeMap<String, String>>,
    #[serde(default)]
    kind: Option<String>,
}

impl ExchangeAdapter {
    /// The pure transform: export bytes → decoded corpus.
    ///
    /// Field mapping: `id` → `stable_source_key` (the
    /// idempotency key the bridge derives the lineage from), `content` →
    /// a single `"markdown"` body block, `tags` → `tags`, and the
    /// extended fields populated when present. `original_path`
    /// is the joined `path_components` back-compat view, matching the
    /// `NoteIR` doc contract.
    ///
    /// Errors with `VaultKitError::Serialization` on malformed JSON or a
    /// missing required field (`name`, `id`, `content`).
    pub fn decode(&self, data: &[u8]) -> Result<ExchangeExport, VaultKitError> {
        let payload: ExportPayload = serde_json::from_slice(data)
            .map_err(|e| VaultKitError::Serialization(e.to_string()))?;
        let mut notes: Vec<NoteIR> = payload
            .entries
            .into_iter()
            .map(|entry| -> Result<NoteIR, VaultKitError> {
                // Validate path components before projecting them into substrate
                // room paths or vault directory trees — traversal sequences (..)
                // and embedded separators must be rejected at decode time so no
                // downstream adapter can be tricked into escaping the vault root.
                let path_components = validated_path_components(
                    entry.path_components.unwrap_or_default(), &entry.id)?;
                let mut note = NoteIR::new(
                    entry.id,
                    vec![Block::markdown(entry.content)],
                    std::collections::HashMap::new(),
                    Vec::new(),
                    entry.tags.unwrap_or_default(),
                    path_components.join("/"),
                    None,
                    None,
                );
                // Full-fidelity fields: the constructor lands the documented
                // defaults; producers set them directly.
                note.facts = entry.facts.unwrap_or_default();
                note.path_components = path_components;
                note.scope = entry.scope.unwrap_or_default();
                if let Some(kind) = entry.kind {
                    note.kind = kind;
                }
                Ok(note)
            })
            .collect::<Result<Vec<_>, _>>()?;
        // Deterministic order, sorted by stable_source_key — the
        // VaultAdapter contract, so repeated decodes are stable.
        notes.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));
        Ok(ExchangeExport { name: payload.name, notes })
    }
}

/// Validate the `path_components` array from a decoded export entry.
///
/// Path components are semantic labels, not filesystem paths. Embedded
/// separators, traversal sequences (`..`), absolute-path markers, and empty
/// strings are invalid because they may be reinterpreted as filesystem escape
/// paths when a downstream adapter (e.g. `ObsidianAdapter::from_ir`) projects
/// them into a vault directory tree.
fn validated_path_components(
    components: Vec<String>,
    entry_id: &str,
) -> Result<Vec<String>, VaultKitError> {
    for component in &components {
        if component.is_empty()
            || component == "."
            || component == ".."
            || component.contains('/')
            || component.contains('\\')
            || component.starts_with('~')
        {
            return Err(VaultKitError::AdapterError(format!(
                "unsafe pathComponents entry {:?} in export entry {entry_id}",
                component
            )));
        }
    }
    Ok(components)
}
