//! `ExchangeAdapter::encode`: an `ExchangeExport` to canonical exchange export JSON.

use super::{ExchangeAdapter, ExchangeExport};
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;

impl ExchangeAdapter {
    /// The pure transform: decoded corpus → canonical export bytes. The
    /// inverse of `decode`: `decode(encode(x)) == x` for every
    /// `ExchangeExport` whose notes carry only format-representable
    /// fields, and `encode(decode(bytes))` is the canonical form of any
    /// valid export — idempotent, so re-encoding is byte-stable.
    ///
    /// Canonical form (cross-language byte-equality contract, same
    /// conventions as `CorpusDocument::canonical_json`): entries sorted
    /// ascending by `id` regardless of input order; object keys sorted
    /// ascending via an explicit `sort_keys` pass (independent of whether
    /// serde_json's map is BTree- or IndexMap-backed); compact output; forward
    /// slashes unescaped; extended entry keys omitted at their documented
    /// defaults (`tags`/`facts`/`pathComponents` empty, `scope` empty,
    /// `kind == "note"`); `FactIR` optional keys omitted when `None`.
    /// The golden output `Tests/VaultKitTests/Fixtures/exchange_export_canonical.json`
    /// pins this form byte-for-byte.
    ///
    /// Fields the export format CANNOT carry (never silently dropped). The format's entry shape
    /// is `{ id, content, tags?, facts?, pathComponents?, scope?, kind? }`,
    /// so these `NoteIR` fields do not survive `encode`:
    ///
    /// - `frontmatter` — no frontmatter map in the export shape
    /// - `links` — the tool has no wikilink concept; link relations
    ///   travel as `facts` when the producer models them
    /// - `origin_date` — no per-entry timestamp key
    /// - `source` — no attachment/source-ref key
    /// - `moot_id` — no lineage key; a re-import resolves identity from
    ///   `id` → `stable_source_key` (FNV fallback), not `moot_id`
    /// - `body` block structure — `content` is the flattened body
    ///   (blocks joined by newline); multiple blocks collapse to one
    ///   `"markdown"` block on re-read, and non-`"markdown"` block kinds
    ///   are not preserved
    /// - `original_path` is NOT lost but is derived: it re-materializes
    ///   as `path_components.join("/")` on decode, so a note whose
    ///   `original_path` disagrees with its `path_components` reads back
    ///   with the components-derived view
    pub fn encode(&self, export: &ExchangeExport) -> Result<String, VaultKitError> {
        use serde_json::{Map, Value};
        use crate::corpus_document::sort_keys;

        let mut sorted: Vec<&NoteIR> = export.notes.iter().collect();
        sorted.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));

        let mut entries: Vec<Value> = Vec::with_capacity(sorted.len());
        for note in sorted {
            // Insertion order does not matter: sort_keys (applied below)
            // sorts all object keys recursively. Needed because
            // `preserve_order` may make Map IndexMap-backed, so a plain
            // Map::new() does not guarantee sorted output.
            let mut obj = Map::new();
            obj.insert("id".to_string(), Value::String(note.stable_source_key.clone()));
            obj.insert("content".to_string(), Value::String(note.flattened_body()));
            if !note.tags.is_empty() {
                obj.insert(
                    "tags".to_string(),
                    serde_json::to_value(&note.tags)
                        .map_err(|e| VaultKitError::Serialization(e.to_string()))?,
                );
            }
            if !note.facts.is_empty() {
                obj.insert(
                    "facts".to_string(),
                    serde_json::to_value(&note.facts)
                        .map_err(|e| VaultKitError::Serialization(e.to_string()))?,
                );
            }
            if !note.path_components.is_empty() {
                obj.insert(
                    "pathComponents".to_string(),
                    serde_json::to_value(&note.path_components)
                        .map_err(|e| VaultKitError::Serialization(e.to_string()))?,
                );
            }
            if !note.scope.is_empty() {
                obj.insert(
                    "scope".to_string(),
                    serde_json::to_value(&note.scope)
                        .map_err(|e| VaultKitError::Serialization(e.to_string()))?,
                );
            }
            if note.kind != "note" {
                obj.insert("kind".to_string(), Value::String(note.kind.clone()));
            }
            entries.push(Value::Object(obj));
        }

        let mut top = Map::new();
        top.insert("name".to_string(), Value::String(export.name.clone()));
        top.insert("entries".to_string(), Value::Array(entries));
        // sort_keys reconstructs every object from a sorted Vec, making
        // key order ascending-lexicographic regardless of whether serde_json's
        // Map is BTree- or IndexMap-backed.
        serde_json::to_string(&sort_keys(Value::Object(top)))
            .map_err(|e| VaultKitError::Serialization(e.to_string()))
    }
}
