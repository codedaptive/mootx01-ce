//! vault-kit — the VaultKit crate.
//!
//! Over 150 lines: a crate root is the crate-layout doc, the module list and the
//! public re-exports; none of it can move without changing a path or the crate doc.
//!
//! VaultKit bridges a MOOT estate to a human-readable Markdown vault in
//! both directions. The substrate stays authoritative; the vault is a
//! projection (export) or an external source (import). Obsidian is the
//! first adapter, behind a modular `VaultAdapter` seam.
//!
//! `NoteIR` and its companion types are the language-neutral contract. The
//! FNV-1a 128-bit `lineage_id` derivation in `DrawerMapping` is pinned
//! byte-for-byte by the vectors in `tests/fnv_vector.rs`.
//!
//! ## Crate layout
//!
//! - `note_ir` — `NoteIR`, `Block`, `WikiLink`, `SourceRef`, `OccurredAt`,
//!   `FactIR` (the language-neutral IR boundary contract, full-fidelity
//!   per data-movement privacy tiers).
//! - `corpus_document` — `CorpusDocument` (the versioned canonical JSON
//!   interchange envelope; deterministic encode, strict versioned decode).
//! - `vault_adapter` — `VaultAdapter` trait (format ⇄ `NoteIR`).
//! - `obsidian_adapter` — `ObsidianAdapter: VaultAdapter` (Markdown/YAML/
//!   wikilink/tag ⇄ `NoteIR`; one `.md` file = one `NoteIR`).
//! - `withholding_vault_adapter` — `WithholdingVaultAdapter: VaultAdapter`
//!   (an adapter that can leave held note paths unwritten on export).
//! - `obsidian_adapter_withholding` — `ObsidianAdapter`'s write path, as its
//!   `WithholdingVaultAdapter` impl.
//! - `note_from_markdown` — one vault Markdown file's text → `NoteIR`, as
//!   `ObsidianAdapter` reads it.
//! - `parse_hyphenated_uuid` — a note's `moot_id`, accepted only in the
//!   hyphenated UUID form Swift's `UUID(uuidString:)` takes.
//! - `deserialize_moot_id` — the `mootID` JSON key, decoded as Swift's
//!   `decodeIfPresent(UUID.self)` does (S-574).
//! - `key_by_name` — note name → first `stable_source_key` with that name.
//! - `read_contained_vault_file` — reads one vault note's text inside the
//!   vault root, refusing symlinks and non-regular files.
//! - `read_contained_vault_file_after_open` — that read, with a hook after its
//!   file's open; reads from the open handle.
//! - `collect_md_files` — `ObsidianAdapter`'s import walk; it and the
//!   contained read open every entry below the vault root relative to its
//!   open parent folder, without following links: `vault_dir` (`VaultDir`;
//!   its Windows flags in `vault_dir_windows_flags`), `open_vault_root`, `open_vault_component` (`VaultComponent`,
//!   `VaultComponentKind`), `list_vault_dir`, `stat_vault_entry` (unix) and
//!   `read_vault_walk_entry`. The contained read also uses
//!   `folder_link_stays_inside` and `read_vault_link_target` (`readlinkat`)
//!   to word a folder-link refusal; neither follows a link.
//! - `exchange_adapter` — `ExchangeAdapter: VaultAdapter` (external
//!   memory-tool JSON export ⇄ `NoteIR`, in both directions).
//! - `corpus_projection` — `Vec<NoteIR>` → `ExternalCorpus` so migration
//!   verification and the fidelity benchmark are fed from the adapter
//!   pipeline.
//! - `drawer_mapping` — `DrawerMapping`, `ImportOutcome`, `ExportProjection` (`NoteIR` ⇄
//!   substrate `Drawer`/`Tunnel` via the GLK verb surface).
//! - `vault_bridge` — `VaultBridge`, `ImportReport`, `ExportReport` (the public facade);
//!   its child `export_withholding` exports while withholding held paths.
//! - `palace_bridge` — `PalaceBridge`, returning `vault_bridge`'s `ImportReport` (direct palace →
//!   substrate import, bypassing NoteIR; applies four import guards:
//!   tombstone, content-idempotent dedup, sensitivity floor, tunnel sig dedup).
//! - `json_import_bridge` — `JsonImportBridge` + seed-file schema v1 types
//!   (the fourth import lane: rigid versioned JSON with total pre-write
//!   validation, a resumable re-import that skips records stored exactly as
//!   the seed says and refuses a differing lineage, file-order ingestion;
//!   see `docs/reference/VAULTKIT_JSON_IMPORT_FORMAT.md`).
//! - `import_policy` — `BULK_WINDOW`, `STREAM_THRESHOLD`, `use_bulk` (the
//!   import write-strategy knobs; only `vault_bridge` consults `use_bulk`).
//! - `mem_palace_chroma_adapter` — `MemPalaceChromaAdapter: VaultAdapter`
//!   (direct MemPalace store reader to `NoteIR`).
//! - `mcp_stdio_client` — minimal MCP client over a local stdio server
//!   (`initialize`, `tools/list`, `tools/call`) for the outbound pump.
//! - `palace_pump` — the outbound pump: MOOTx01 data to MemPalace over its
//!   live MCP server.
//! - `palace_pump_mapping` — per-item MemPalace write calls: `add_drawer`
//!   arguments from one `NoteIR` (`make_args`), and the call for each of the
//!   four nouns from one `PalaceItem` (`call`).
//! - `palace_payload_envelope` — deterministic, lossless envelope for the
//!   `NoteIR` fields `add_drawer` cannot carry.
//! - `palace_response_parsing` — parses the MemPalace tool responses the
//!   pump depends on.
//! - `palace_drift_detector` — diffs the live MemPalace tool surface against
//!   the pump's expected manifest.
//! - `palace_item` — `PalaceItem`, the four-noun unit the pump moves
//!   (drawer, tunnel, KG fact, diary entry).
//! - `vault_class_marker` — the vault-class mark (LocusKit operational bit
//!   30) and its upgrade backfill.
//! - `vault_export_scope` — `VaultExportScope` (which drawers an export
//!   includes).
//! - `sha256_hex` — the dependency-free lowercase-hex SHA-256 digest.
//! - `vault_export_manifest` — `VaultExportManifest` (the vault's
//!   `.moot/export-manifest.json`); its merge is in
//!   `vault_export_manifest_merging`, its JSON codec in
//!   `vault_export_manifest_codec`, its on-disk `read` and `merge` in
//!   `export_manifest_disk` (helpers in `lstat_type`,
//!   `ensure_contained_directory`, `existing_bytes`, `io_error`,
//!   `export_manifest_disk_lock` (unix), `merge_lock_api`, `with_merge_lock`,
//!   `linked_path_detail` and `windows_merge_lock_api` (Windows) and
//!   `export_manifest_disk_replace`; the merge refuses only on builds that are
//!   neither unix nor Windows).
//! - `vault_export_manifest_entry` — `VaultExportManifestEntry` (one file's
//!   stamp: SHA-256 and drawer row id); its constructor and hash are in
//!   `vault_export_manifest_entry_stamp`.
//! - `manifest_json_value` — the manifest's JSON value, which keeps each
//!   number's source text; its canonical writer is in
//!   `manifest_json_value_canonical_json`, its parser in
//!   `manifest_json_value_parse` (string literals in `read_json_string`,
//!   number literals in `read_json_number`, its nesting limit in
//!   `manifest_json_value_maximum_depth`) and the integer-field rule in
//!   `manifest_number`.
//! - `canonical_key` — a manifest key in Unicode NFC, under which
//!   canonically equivalent keys are one key (R-372); `canonical_index` maps
//!   a manifest map's canonical keys to its stored keys; `canonical_batch`
//!   makes one batch one entry per canonical key (first key, last value).
//! - `iso8601_seconds` — a Unix time as a UTC ISO 8601 whole-second instant.
//! - `drawer_id_by_lineage` — exported drawers' lineage → row `id`, for
//!   `ExportProjection`.
//! - `resident` — the resident vault sync: `VaultResidentService`, its
//!   types, pure cores, import and export cycles, the startup resync and its
//!   restart decision, the export-manifest stamps, vault file access and
//!   watcher. The module is crate-private; the crate root publishes the
//!   service, `VaultWatcher`, the error, config and clock, `ReconcileReport`,
//!   `ResidentConflict`, `BlockedVaultDeletion`, `BlockedVaultImport` with
//!   `BlockedVaultImportReason`, and `is_vault_fenced`.
//! - `test_seams` — test support for the crate's own integration tests (unit
//!   tests and the `test-seams` feature only; never product surface).
//! - `error` — `VaultKitError` (MOOTx01Error-style structured error enum).
//!
//! ## Conformance
//!
//! The FNV-1a 128-bit lineage-ID derivation in `drawer_mapping::lineage_id`
//! is pinned byte-for-byte by the canonical vectors in `tests/fnv_vector.rs`.

#![deny(rust_2018_idioms)]

mod canonical_batch;
mod canonical_index;
mod canonical_key;
mod collect_md_files;
pub mod corpus_document;
pub mod corpus_projection;
mod create_contained_parent;
mod drawer_id_by_lineage;
pub mod drawer_mapping;
mod enqueue_missing_drawers;
mod enqueue_missing_drawers_between;
mod ensure_contained_directory;
pub mod error;
pub mod exchange_adapter;
mod existing_bytes;
mod export_manifest_disk;
#[cfg(unix)]
mod export_manifest_disk_lock;
#[cfg(any(unix, windows))]
mod export_manifest_disk_replace;
mod folder_link_stays_inside;
pub mod import_policy;
mod io_error;
mod iso8601_seconds;
pub mod json_import_bridge;
mod json_string;
mod key_by_name;
mod linked_path_detail;
mod list_vault_dir;
mod lock_coordinator;
mod lstat_type;
mod manifest_json_value;
mod manifest_json_value_canonical_json;
mod manifest_json_value_maximum_depth;
mod manifest_json_value_parse;
mod manifest_number;
pub mod mcp_stdio_client;
pub mod mem_palace_chroma_adapter;
mod merge_lock_api;
mod note_from_markdown;
pub mod note_ir;
pub mod obsidian_adapter;
mod open_vault_component;
mod open_vault_root;
mod obsidian_adapter_withholding;
pub mod palace_bridge;
mod parse_hyphenated_uuid;
mod deserialize_moot_id;
pub mod palace_drift_detector;
pub mod palace_item;
pub mod palace_payload_envelope;
pub mod palace_pump;
pub mod palace_pump_mapping;
pub mod palace_response_parsing;
mod read_contained_vault_file;
mod read_contained_vault_file_after_open;
mod read_json_number;
mod read_json_string;
mod read_vault_link_target;
mod read_vault_walk_entry;
pub(crate) mod resident;
mod sha256_hex;
mod signature_key;
mod publish_exclusive;
mod stage_and_rename;
#[cfg(unix)]
mod stat_vault_entry;
// Test support for this crate's own integration tests (the `test-seams` feature,
// S-506); never product surface.
#[cfg(any(test, feature = "test-seams"))]
pub mod test_seams;
pub mod vault_adapter;
pub mod vault_bridge;
pub mod vault_class_marker;
mod vault_component;
mod vault_component_kind;
mod vault_dir;
#[cfg(windows)]
mod vault_dir_windows_flags;
mod vault_export_manifest;
mod vault_export_manifest_codec;
mod vault_export_manifest_entry;
mod vault_export_manifest_entry_stamp;
mod vault_export_manifest_merging;
pub mod vault_export_scope;
#[cfg(windows)]
mod windows_merge_lock_api;
mod with_merge_lock;
mod withholding_vault_adapter;

// Test-only temp path guard, shared by the unit tests in this crate.
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod fixed_drawer;
#[cfg(test)]
mod canonical_batch_tests;
#[cfg(test)]
mod canonical_index_tests;
#[cfg(test)]
mod canonical_key_tests;
#[cfg(test)]
mod key_by_name_tests;
#[cfg(test)]
mod parse_hyphenated_uuid_tests;
#[cfg(test)]
mod deserialize_moot_id_tests;
#[cfg(test)]
mod note_from_markdown_tests;
#[cfg(test)]
mod sha256_hex_tests;
#[cfg(test)]
mod vault_class_marker_refusal_tests;
#[cfg(test)]
mod vault_export_manifest_tests;
#[cfg(test)]
mod vault_export_manifest_merging_tests;
#[cfg(test)]
mod vault_export_manifest_codec_tests;
#[cfg(test)]
mod manifest_json_value_tests;
#[cfg(test)]
mod manifest_json_value_canonical_json_tests;
#[cfg(test)]
mod manifest_json_value_maximum_depth_tests;
#[cfg(test)]
mod read_json_number_tests;
#[cfg(test)]
mod iso8601_seconds_tests;
#[cfg(test)]
mod drawer_id_by_lineage_tests;
#[cfg(test)]
mod read_json_string_tests;
#[cfg(test)]
mod error_tests;
#[cfg(test)]
mod io_error_tests;
#[cfg(test)]
mod linked_path_detail_tests;
#[cfg(test)]
mod with_merge_lock_tests;

pub use corpus_document::{CorpusDocument, CURRENT_FORMAT_VERSION};
pub use drawer_mapping::{DrawerMapping, ExportProjection, ImportOutcome};
pub use error::VaultKitError;
pub use exchange_adapter::{ExchangeAdapter, ExchangeExport};
pub use json_import_bridge::{
    JsonImportLimits, JsonSeedFact, JsonSeedFile, JsonSeedRecord, JsonSeedTunnel,
};
pub use mcp_stdio_client::{McpCallResult, McpClientError, McpStdioClient};
pub use mem_palace_chroma_adapter::MemPalaceChromaAdapter;
pub use note_ir::{Block, FactIR, NoteIR, OccurredAt, SourceRef, WikiLink};
pub use obsidian_adapter::ObsidianAdapter;
pub use palace_drift_detector::{
    diff as palace_drift_diff, expected_manifest as palace_expected_manifest, PalaceDriftFinding,
    PalaceExpectedTool, PalaceLiveTool,
};
pub use palace_item::{PalaceItem, PalaceNoun};
pub use palace_payload_envelope::{
    decode as palace_envelope_decode, decode_fields as palace_envelope_decode_fields,
    encode as palace_envelope_encode, encode_fields as palace_envelope_encode_fields,
    reconstruct_note as palace_reconstruct_note, DecodedFields, EnvelopeDecodeError,
    PalaceEnvelopePayload,
};
pub use palace_pump::{
    CheckpointQueue, PalaceItemJobPayload, PalacePump, PalacePumpError, PalacePumpItemResult,
    PalacePumpResult, PumpJobPayload,
};
pub use palace_pump_mapping::{
    call as palace_item_call, make_args as palace_make_args, PalaceCall, PalaceDrawerArgs,
};
pub use palace_response_parsing::{
    assigned_id_key, parse_add_drawer_id, parse_assigned_id, parse_get_drawer, PalaceFetchedDrawer,
    PalaceResponseError,
};
pub use resident::blocked_vault_deletion::BlockedVaultDeletion;
pub use resident::blocked_vault_import::BlockedVaultImport;
pub use resident::blocked_vault_import_reason::BlockedVaultImportReason;
pub use resident::is_vault_fenced::is_vault_fenced;
pub use resident::reconcile_report::ReconcileReport;
pub use resident::resident_clock::ResidentClock;
pub use resident::resident_conflict::ResidentConflict;
pub use resident::vault_resident_config::VaultResidentConfig;
pub use resident::vault_resident_error::VaultResidentError;
pub use resident::vault_resident_service::VaultResidentService;
pub use resident::vault_watcher::VaultWatcher;
pub use vault_adapter::VaultAdapter;
pub use vault_bridge::{ExportReport, ImportReport, VaultBridge};
pub use vault_export_manifest::VaultExportManifest;
pub use vault_export_manifest_entry::VaultExportManifestEntry;
pub use vault_export_scope::VaultExportScope;
