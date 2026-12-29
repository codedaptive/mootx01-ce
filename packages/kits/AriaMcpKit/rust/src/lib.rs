//! `aria-mcp` — the ARIA_MCP Rust server library.
//!
//! This crate links the Rust kits (cognition-kit, genius-locus-kit,
//! locus-kit) and hosts them behind a JSON-RPC 2.0 / newline-delimited-JSON
//! stdio transport. The wire contract is `docs/reference/ARIA_MCP_INTERFACE.md`.
//!
//! # Architecture
//!
//! ```text
//! stdin (newline-delimited JSON frames)
//!   └─► framing::read_frames
//!         └─► serving_lib::JSONRPCRequest::decode
//!               └─► dispatcher::Dispatcher::handle
//!                     ├─► surface::SelectedSurface::decode (v2 admission + frozen gate)
//!                     └─► surface::execute  ──► v2::{core_memory, estate_diagnostics, …}
//!                                                 ├─► (the ARIA v2 tools)
//! stdout (newline-delimited JSON responses)
//! ```
//!
//! # No-FFI law
//!
//! This binary never calls Swift and Swift never calls it. The two servers
//! (Swift ARIA_MCP and this Rust server) are wire-contract peers: the same
//! JSON-RPC methods, the same tool names, the same tool descriptions —
//! but each is a complete, independent vertical using its own kit stack.
//!
//! # Surface boundary
//!
//! Surface: interface (Tier 1–5 + maintenance/admin), 1 federation, recipe, lens, and vault tools.
//! Vault tools are backed by `vault-kit` (`VaultBridge`, `ObsidianAdapter`,
//! `DrawerMapping`). The ARIA layer owns the SHA-256 sidecar manifest for drift
//! detection.
//! The estate is selected by the host through the estate catalog and passed to
//! `runtime::run` as a `RuntimeEstate` (SQLite, PostgreSQL or in-memory).

mod admit_existing_sqlite_estate;
pub mod build_serial;
pub mod coaching_engine;
// community_handler: the host's community-tool hook, reached only through
// `Dispatcher::handle_authenticated`, and the recall policy its calls carry.
pub mod community_handler;
mod column_three_text;
// mode_registry: the five-mode roster, RecallVariant enum, and ModeDeclaration parser.
// Modes are advisory and fail-open.
pub mod mode_registry;
// mode_session_state: per-session sticky mode state and call counters.
// Uses Mutex for interior mutability.
pub mod mode_session_state;
pub mod dataset_tools;
pub mod dispatch;
pub mod dispatcher;
mod dispatcher_jsonrpc_handler;
mod dispatcher_jsonrpc_handler_jsonrpc_handler;
pub mod estate_posture;
// first_party_provider: the fixed first-party operation contract, served only
// through `Dispatcher::handle_authenticated` (S-533).
pub mod first_party_provider;
#[cfg(test)]
mod first_party_provider_tests;
// monitoring_control: injection seam for daemon telemetry monitoring state.
// AriaMcpKit defines the trait; serve host injects the StatsStore-backed impl.
pub mod monitoring_control;
pub mod mootx01_serving_profile;
#[cfg(test)]
mod mootx01_serving_profile_tests;
// dream_runner: one-shot dreaming cycle for `mootx01 dream`.
// Provides `run_one_dreaming_cycle_with_after_open` so the `dream` subcommand
// in `mootx01` can invoke dreaming without a direct dep on neuron-kit.
pub mod dream_runner;
// estate_host: everything one served estate runs besides answering calls
// (governor, duty workers, matrix refresh, marker, close). The default estate
// and every mounted estate run under the same type.
pub mod estate_host;
pub mod estate_registry;
// governor_topology_adapter: the AriaMcpKit adapter that bridges
// neuron_kit::GovernorTopologySink → observer_sink::StatsStore.
// NeuronKit owns the governor and the trait; AriaMcpKit owns this adapter.
pub mod governor_topology_adapter;
pub mod http_server;
pub mod interface_tools;
pub mod recall_skim;
pub mod recall_distillation;
pub mod memory_adapter;
pub mod recall_discrimination;
// result_composer: the shared result composer for every ARIA MCP return shape
// (docs/reference/ARIA_MCP_SPEC.md § 8 composer invariant). All render functions are free
// functions in this module; the typed intermediates (CandidateRowData,
// ControlSignals, etc.) are exported for use by callers and the conformance
// suite. Public so composer_conformance.rs integration tests can drive it.
pub mod result_composer;
pub mod recipe_tools;
pub mod runtime;
pub mod process_model_runtime;
pub mod read_snapshot;
mod classifier_package;
mod lattice_scorer_builder;
mod recall_compression_builder;
pub mod recall_token_scorer_registry;
mod runtime_accounting;
pub use runtime::stats_store_path; // re-exported for integration tests
pub use runtime::build_fact_extraction_cycle; // re-exported for integration tests
pub use runtime::activate_and_build_extraction_cycle; // re-exported for integration tests
pub mod sensitivity_grant_ledger;
pub mod server;
pub mod session_protocol;
pub mod surface;
pub mod surfaced_recall_ledger;
pub mod tool_list;
pub mod tool_mutation_inventory;
mod manifest_drift;
#[cfg(test)]
mod manifest_drift_tests;
mod await_drain_retrying_timeout;
#[cfg(test)]
mod await_drain_retrying_timeout_tests;
mod path_is_within;
#[cfg(test)]
mod path_is_within_tests;
mod reconcile_import_set;
mod restamp_imported;
mod sha256_hex;
pub mod vault_export_stamps;
pub mod vault_manifest_version_gate;
pub mod vault_tools;
pub mod v2;
// periodic_coach: deterministic coaching block renderer for the v2 periodic
// coaching system. Exposes `render_block` for the v2 dispatcher wiring and
// is pinned by the golden-pin fixture tests in both ports.
pub mod periodic_coach;
// RAII scratch paths shared by the in-module tests; the dev-only `test-seams` feature
// also compiles them on unix for `runtime::mootai_install_test_support` and for the
// child-launch tests in rust/tests/integration, which use `ScratchDir` through
// `child_launch_test_seams`.
#[cfg(any(test, all(unix, feature = "test-seams")))]
pub(crate) mod test_scratch;
// Dev-only, not product API: the crate-private builders and scratch guard the
// child-launch tests in rust/tests/integration use.
#[cfg(any(test, feature = "test-seams"))]
pub mod child_launch_test_seams;

pub mod preferred_worker_builder;
