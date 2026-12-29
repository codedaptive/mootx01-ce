//! MemPalaceChromaAdapter — the direct MemPalace → MOOTx01 importer (read side
//! of the MemPalace migration lane). Output is byte-identical across ports;
//! the fixtures under `Tests/VaultKitTests/Fixtures/mempalace/` pin it.
//!
//! MemPalace persists THREE stores under one palace root (`~/.mempalace`):
//!
//!   1. `palace/chroma.sqlite3` — a standard ChromaDB SQLite file. Two
//!      collections: `mempalace_drawers` (drawer chunks, including
//!      `type=diary_entry` rows) and `mempalace_closets` (closet
//!      summaries). Per-row metadata lives in `embedding_metadata`
//!      (key / string_value / int_value / float_value / bool_value,
//!      joined to `embeddings` by rowid); the full text rides the
//!      metadata key `chroma:document`.
//!   2. `tunnels.json` — explicit cross-wing links, an atomic-replace
//!      JSON list (MemPalace `palace_graph.py`).
//!   3. `knowledge_graph.sqlite3` — KG facts: tables `entities` and
//!      `triples` (MemPalace `knowledge_graph.py`).
//!
//! All three are opened READ-ONLY (`SQLITE_OPEN_READ_ONLY`); the palace
//! is never written. The COMPLETE field → `NoteIR` mapping table is the
//! normative copy; this adapter implements it line for line. Summary of the
//! invariants:
//!
//! - `stableSourceKey` = the raw store id (embedding id / tunnel id / KG
//!   row id), un-namespaced.
//! - Frontmatter keys VERBATIM from MemPalace metadata (no prefixes).
//! - Numeric metadata is stringified BY SQLITE (`CAST(... AS TEXT)` in
//!   the query) so both ports share one float-to-text implementation.
//! - `kind`: `"closet_summary"` / `"diary_entry"` / `"drawer"` /
//!   `"tunnel"` / `"kg_entity"` / `"kg_triple"`.
//! - Nothing dropped: every store field lands in a typed `NoteIR` home
//!   or rides frontmatter verbatim.
//!
//! ## Trust posture: the palace root is UNTRUSTED input
//!
//! A palace root is a directory handed to the importer from outside the
//! estate. "The user chose it" covers a palace they were given, not only
//! one they built — so its size and shape are an attacker-influenced
//! input, not a fact this code may assume. Every read in this module is bounded by
//! [`MemPalaceImportLimits`] and accounted against one
//! [`MemPalaceImportBudget`] for the whole import: a maximum
//! `tunnels.json` size checked BEFORE the file is opened, a maximum row
//! count, a maximum total of materialized bytes, and a SQLite progress
//! guard that abandons a query which burns virtual-machine steps without
//! returning rows.
//!
//! The palace is opened read-only and never written, so this adapter
//! cannot mutate it and does not write outside the estate. Availability
//! is the exposure these bounds close: without them the importer could read an
//! oversized `tunnels.json`, every SQLite row, and every `NoteIR` into memory.
//!
//! One residual is worth knowing rather than assuming away: the queries
//! in this module run against an attacker-authored schema, so a palace that
//! defines `embeddings` / `collections` / `entities` / `triples` as VIEWS
//! executes its own SQL inside this connection. Read-only blocks writes
//! and no filesystem-reach function is enabled, which leaves SQLite's own
//! parser surface plus availability — and the step budget bounds the
//! availability half. `PRAGMA trusted_schema=OFF` would close the rest;
//! it is deliberately NOT set here because it changes how SQLite treats a
//! foreign file and a real palace has never needed it. Do not upgrade
//! this comment to "no confidentiality or integrity risk" without it.
//!
//! Every limit fails with an error naming the limit AND the observed
//! value, because an import that dies on an unexplained cap is worse than
//! one that is slow. The limit VALUES must match across ports; divergent caps
//! would mean an import that succeeds in one port and fails in the other.

mod canonical_iso8601_from_mem_palace;
mod chroma_adapter;
mod chroma_adapter_vault_adapter;
mod chroma_note;
mod chroma_notes;
mod chroma_relative_path;
mod file_byte_count;
mod kg_entity_note;
mod kg_triple_note;
mod kg_triple_row;
mod knowledge_graph_notes;
mod knowledge_graph_relative_path;
mod max_import_rows;
mod max_materialized_bytes;
mod max_sqlite_vm_steps;
mod max_tunnels_json_bytes;
mod mem_palace_import_budget;
mod mem_palace_import_budget_impl;
mod mem_palace_import_limits;
mod metadata_rows;
mod metadata_segment_id;
mod open_read_only;
mod sqlite_progress_grain;
mod text_bytes;
mod tunnel_notes;
mod tunnels_relative_path;

pub use canonical_iso8601_from_mem_palace::canonical_iso8601_from_mem_palace;
pub use chroma_adapter::MemPalaceChromaAdapter;
pub use max_import_rows::MAX_IMPORT_ROWS;
pub use max_materialized_bytes::MAX_MATERIALIZED_BYTES;
pub use max_sqlite_vm_steps::MAX_SQLITE_VM_STEPS;
pub use max_tunnels_json_bytes::MAX_TUNNELS_JSON_BYTES;
pub use mem_palace_import_budget::MemPalaceImportBudget;
pub use mem_palace_import_limits::MemPalaceImportLimits;
pub use sqlite_progress_grain::SQLITE_PROGRESS_GRAIN;

pub(crate) use chroma_relative_path::CHROMA_RELATIVE_PATH;
pub(crate) use file_byte_count::file_byte_count;
pub(crate) use knowledge_graph_relative_path::KNOWLEDGE_GRAPH_RELATIVE_PATH;
pub(crate) use metadata_rows::metadata_rows;
pub(crate) use metadata_segment_id::metadata_segment_id;
pub(crate) use open_read_only::open_read_only;
pub(crate) use tunnels_relative_path::TUNNELS_RELATIVE_PATH;

/// Covers the adapter scans that take a connection (segment lookup, metadata
/// scan). The entities and triples scans need real files; their prepare prefixes
/// are covered by the integration test knowledge_graph_prepare_failures_name_the_scan.
/// The two palace_bridge labels need a real palace and remain checked by review.
/// VAULTKIT_SPEC § 6.
#[cfg(test)]
#[path = "mem_palace_chroma_adapter_tests.rs"]
mod tests;
