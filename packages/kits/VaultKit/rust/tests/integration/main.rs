//! The VaultKit integration-group program. Run with GROUP=integration.
//!
//! It holds the tests that need something real beyond the code under test:
//! - `vault_import_reindex_passes` imports a vault larger than one encode reindex pass.
//! - `vault_class_marker_tests` and `charter_hint_export` provision a GLK estate
//!   (`EmbeddingModelConfig::Deterministic` mounts a real `CorpusContentEngine`).
//! - `import_walk_no_follow` checks name filters and swaps real vault files for symlinks and a FIFO between the import walk's type check and its read, through `vault_kit::test_seams::to_ir_before_read`.
//! - `vault_folder_swap` swaps real vault folders during import walks and contained reads through `vault_kit::test_seams`.
//! - `import_row_bound` runs a 4,002-row import on a real SQLite file and checks the
//!   per-transaction row bound. The timed hold check on the same import is in the
//!   validation program (`tests/validation/`).
//! - `mem_palace_adapter` reads the fixture palace (and the live host palace, when present);
//!   its file-free tests are in the unit program's file of the same name.
//! - `json_import_scoped_encode` provisions GLK estates and imports JSON into them.
//! - `legacy_triple_id_reimport` imports the fixture palace into a real in-memory estate, changes
//!   one fact row (after a pre-KH reshape of its facts, in three of its four cases) and re-imports it.
//! - `pre_kh_reimport` imports the fixture palace into a real in-memory estate, reshapes its facts
//!   to the pre-KH shape and re-imports the palace twice.
//! - `export_projection_row_ids` is zone integration: export uses a real in-memory estate coordinator.
//! - `exchange_adapter_staging` writes real files and links through ExchangeAdapter, test_seams::stage_and_rename and
//!   test_seams::publish_exclusive_with.
//! - `palace_pump_live` drives a real `mempalace-mcp` server; it is `#[ignore]`d.
//! - `palace_refused_batch` and `palace_init_refusal` write chroma and knowledge-graph SQLite
//!   palaces to disk (the refused-batch re-run and the SQLite initialisation refusal);
//!   `palace_init_refusal` also reads the fixture palace.
//! - `resident_vault_watcher` needs a real directory, real mtimes and the watcher's own timer.
//! - `resident_vault_watcher_memory` runs a started watcher (its poll thread waiting out a long interval) over the in-memory
//!   vault, polled on demand, through `vault_kit::test_seams`.
//! - `resident_cycle_gate` blocks real threads on the resident's cycle gate, through
//!   `vault_kit::test_seams::CycleGate`.
//! - `resident_service_disk` needs a real vault directory and the resident's timer.
//! - `resident_service_estate_poll` waits on the real estate-poll thread to return after `stop`.
//! - `resident_service_lifecycle`, `resident_service_reconcile`, `resident_service_screen`, `resident_service_conflicts`,
//!   `resident_service_holds`, `resident_service_restarts`, `resident_service_failed_scopes`,
//!   `resident_service_import_gate`, `resident_service_index`, `resident_service_lineage_fault`,
//!   `resident_service_partial_write`, `resident_service_retries`, `resident_service_export_recheck` and the `resident_service_more_*`
//!   modules, and `resident_service_stamps`, open an in-memory GLK estate
//!   for the resident service and drive it through `vault_kit::test_seams`.
//! - `obsidian_adapter_withholding` writes notes and folder indexes to a real directory, symlinks
//!   included, through `vault_kit::test_seams::from_ir_withholding`.
//! - `vault_export_manifest_disk` and `vault_export_manifest_disk_more` use real files and symlinks.
//!   `vault_export_manifest_disk_merge` drives `read` and `merge` on a real `.moot` directory;
//!   `vault_export_manifest_disk_helpers` drives the manifest's path checks, no-follow read, flock
//!   lock and atomic replace on real files, links and locks, through `vault_kit::test_seams`.
//! - `read_contained_vault_file` reads real files, directories and symlinks, through
//!   `vault_kit::test_seams::read_contained_vault_file`; swaps, renames and removals after the open go
//!   through `vault_kit::test_seams::read_contained_vault_file_after_open`.
//! - `create_contained_parent` creates write parents in real directories, symlinks included,
//!   through `vault_kit::test_seams::create_contained_parent`.
//! - `vault_bridge_export_withholding` opens an in-memory GLK estate and exports it through
//!   `VaultBridge`'s withholding export, through `vault_kit::test_seams`.
//! - `charter_and_provenance` exports to and re-imports from a real temp vault directory.
//! - `exchange_adapter_disk` writes real export files in a temp directory, nested
//!   directories included.
//! - `idempotent_import` imports and re-imports real temp vault directories.
//! - `lineage_guard` writes hostile notes into a real temp vault directory and re-imports it.
//! - `obsidian_adapter_disk` reads and writes real temp vault directories and files,
//!   symlinks included.
//! - `privacy_tiers` exports to and imports from real temp vault directories; its file-free
//!   KG-fact tier tests are in the unit program's file of the same name.
//! - `mcp_stdio_child_stderr` spawns a real `sh` MCP server through `McpStdioClient::connect`
//!   and reads what it wrote to a temp file.
//! - `mcp_stdio_closed_stdin` spawns a real `sh` MCP server through `McpStdioClient::connect`
//!   and runs alone in a re-executed copy of this program.
//! - `vault_containment_fields` writes and reads a real temp vault through `from_ir` and
//!   `vault_kit::test_seams::read_contained_vault_file`, checking the lexical containment refusals
//!   (absolute paths, empty, `.`, leading-`~` and `:` fields): `from_ir` writes nothing and the read
//!   returns an error.

#[path = "../common/mod.rs"]
mod common;

#[path = "../charter_support.rs"]
mod charter_support;

#[path = "../palace_reimport_support.rs"]
mod palace_reimport_support;

mod charter_and_provenance;
mod charter_hint_export;
mod create_contained_parent;
mod exchange_adapter_disk;
mod exchange_adapter_staging;
mod export_projection_row_ids;
mod folder_link_stays_inside;
mod idempotent_import;
#[path = "../import_hold_probe.rs"]
mod import_hold_probe;
mod import_retrain_request;
mod import_row_bound;
mod import_walk_no_follow;
mod json_import_scoped_encode;
mod legacy_triple_id_reimport;
mod lineage_guard;
mod mcp_stdio_child_stderr;
mod mcp_stdio_closed_stdin;
mod mem_palace_adapter;
mod obsidian_adapter_disk;
mod obsidian_adapter_withholding;
mod palace_init_refusal;
mod palace_pump_live;
mod palace_refused_batch;
mod pre_kh_reimport;
mod privacy_tiers;
mod read_contained_vault_file;
mod resident_cycle_gate;
mod resident_service_conflicts;
mod resident_service_disk;
mod resident_service_estate_poll;
mod resident_service_export_recheck;
mod resident_service_failed_scopes;
mod resident_service_holds;
mod resident_service_import_gate;
mod resident_service_index;
mod resident_service_lifecycle;
mod resident_service_lineage_fault;
mod resident_service_more_conflicts;
mod resident_service_more_holds;
mod resident_service_more_lifecycle;
mod resident_service_partial_write;
mod resident_service_reconcile;
mod resident_service_restarts;
mod resident_service_retries;
mod resident_service_screen;
mod resident_service_stamps;
mod resident_service_startup_window;
mod resident_support;
mod resident_vault_watcher;
mod resident_vault_watcher_memory;
mod vault_bridge_export_withholding;
mod vault_class_marker_tests;
mod vault_containment_fields;
mod vault_export_manifest_disk;
mod vault_export_manifest_disk_helpers;
mod vault_export_manifest_disk_merge;
mod vault_export_manifest_disk_more;
mod vault_folder_swap;
mod vault_import_fact_pass;
mod vault_import_reindex_passes;
mod vault_import_sweep_stale_handle;
mod verb_error_storage_class;
