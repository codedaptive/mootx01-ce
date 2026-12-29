// This module file runs past 150 lines: it is the module doc and the mod and
// re-export list, with nothing left to split out.
//! Estate registry — keyed by UUID, with a default estate.
//!
//! One default estate plus a map of additional estates keyed by UUID.
//! An unknown or malformed `estateID` is an `invalidParams` error.
//!
//! # Backend constructors
//!
//! Three backend shapes are available, all wiring semantic recall (BM25 +
//! vector lanes via Corpus + VectorStore) after `coord.open`:
//!
//! - **In-memory** (`new_inmemory`, `new_inmemory_with`, `register_inmemory`):
//!   ephemeral, discarded on process exit. Reached from the product only by
//!   `--in-memory`, which serves it as a transient estate: no federation
//!   identity and no charter seeding.
//!   **Semantic recall lanes are wired** via a separate `InMemoryStorage`
//!   handle used exclusively by the Corpus + VectorStore. The LocusKit tables
//!   (drawers, tunnels, kg_facts) and the CorpusKit/SynapseKit tables (chunks,
//!   vectors) are disjoint namespaces — two handles on the same ephemeral store
//!   is the in-memory equivalent of the SQLite two-handle pattern.
//! - **PostgreSQL** (`new_postgres`, `register_postgres`): pooled durable estate
//!   at a libpq connection string. Pool defaults: size=10, connect_timeout=5.0s,
//!   idle_timeout=300.0s. **Semantic recall lanes are
//!   wired** after `coord.open` using a separate `PostgresStorage` handle with
//!   the same connection string and pool defaults as the DrawerStore. Before the
//!   store is built the open classifies the database (`classify`, which connects):
//!   a database with no tables is new and is given the current layout, one with
//!   tables and no estate ledger is refused, and an existing estate goes through
//!   the migration chain. A frozen
//!   PostgreSQL open is refused (`FROZEN_POSTGRES_OPEN_REFUSED`): the open
//!   writes the schema, manifest defaults and recall migrations before it serves.
//!
//! # Mounts
//!
//! `EstateRegistry::open_mount` opens one more estate (any of the three
//! backends) into the registry's shared coordinator without entering it in the
//! registry's `extras`; a mount is served by its own `EstateHost` and is not
//! reachable from a tool call.
//!
//! Persistence is server-internal — no wire change; the JSON-RPC surface is
//! identical for all three backends. The host resolves its estate from the
//! estate catalog and passes it in as a `server::RuntimeEstate`; nothing here
//! reads an estate path, a connection string or a backend from the
//! environment. See `server::ServerConfig::for_estate`.

// Re-exports GeniusLocusKit's `DrainStatus`, the row type
// `EstateCoordinator::drain_statuses_at` returns. mootx01's `drain` command
// takes it from here for the finisher gate `DrainStatus::encode_settled`.
pub use genius_locus_kit::DrainStatus;

// The registry's types and their impls; each impl part holds whole methods.
mod create_open_config;
#[cfg(test)] mod create_open_config_tests;
mod default_owner;
mod estate_opening;
mod estate_opening_impl;
mod estate_registry_coordinator;
mod estate_registry_inmemory;
mod estate_registry_mount;
mod estate_registry_postgres;
mod estate_registry_register_inmemory;
mod estate_registry_register_postgres;
mod estate_registry_resolve;
mod estate_registry_sqlite;
mod estate_registry_sqlite_maintenance_with;
mod estate_registry_sqlite_open;
mod estate_registry_sqlite_with_created;
mod estate_storage_backend;
mod estate_storage_backend_label;
mod frozen_open_refusals;
mod init_now;
mod install_key_beside;
mod open_estate;
mod registry;
mod require_config_posture;
#[cfg(test)] mod require_config_posture_tests;
mod sqlite_busy_timeout_secs;

pub(crate) use create_open_config::create_open_config;
use default_owner::DEFAULT_OWNER;
pub use estate_opening::EstateOpening;
pub use estate_storage_backend::EstateStorageBackend;
pub use frozen_open_refusals::{FROZEN_POSTGRES_OPEN_REFUSED, FROZEN_SQLITE_FIRST_RUN_REFUSED};
use init_now::INIT_NOW;
pub(crate) use install_key_beside::{estate_key_directory, install_key_beside};
pub use open_estate::OpenEstate;
pub use registry::EstateRegistry;
pub(crate) use require_config_posture::require_config_posture;
pub(crate) use sqlite_busy_timeout_secs::SQLITE_BUSY_TIMEOUT_SECS;

// The coordinator setup shared by the in-memory registry constructors.
mod new_inmemory_coordinator;
use new_inmemory_coordinator::new_inmemory_coordinator;

// Test support, not product surface: `EstateRegistry::new_inmemory_over_store`.
#[cfg(any(test, feature = "test-seams"))]
mod new_inmemory_over_store;

// Helpers the open bodies and the registry methods share.
mod describe_admission_refusal;
#[cfg(test)] mod describe_admission_refusal_tests;
mod estate_format_reason;
#[cfg(test)] mod estate_format_reason_tests;
mod require_refreshable_manifest;
mod seed_wings_non_fatal;
use describe_admission_refusal::describe_admission_refusal;
use estate_format_reason::estate_format_reason;
pub(crate) use require_refreshable_manifest::require_refreshable_manifest;
use seed_wings_non_fatal::seed_wings_non_fatal;

// ---------------------------------------------------------------------------
// Estate-level open bodies — shared by the default estate and by mounts
// ---------------------------------------------------------------------------
// Each function opens ONE estate into a coordinator the caller already built.
// The default constructors build the coordinator, set its coordinator-wide
// state (accounting context, encoder compute units, model directory resolver)
// and call these; `EstateRegistry::open_mount` calls the same functions on the
// registry's shared coordinator and sets none of that, because the default's
// open already did. None of them panics: a failure is an `Err`, and a failure
// after the coordinator admitted the estate closes it again.
// ---------------------------------------------------------------------------
mod classify_postgres_estate;
mod classify_sqlite_estate;
mod close_after_failed_open;
mod lock_coordinator;
mod new_inmemory_store;
mod open_inmemory_estate;
mod open_postgres_estate;
mod open_sqlite_estate;
mod open_sqlite_store;
mod postgres_storage_configuration;
mod sqlite_estate_configuration;
#[cfg(test)] mod sqlite_estate_configuration_tests;
mod wire_or_close;
use classify_postgres_estate::classify_postgres_estate;
use classify_sqlite_estate::classify_sqlite_estate;
use close_after_failed_open::close_after_failed_open;
use lock_coordinator::lock_coordinator;
use new_inmemory_store::new_inmemory_store;
use open_inmemory_estate::open_inmemory_estate;
use open_postgres_estate::open_postgres_estate;
use open_sqlite_estate::open_sqlite_estate;
use open_sqlite_store::open_sqlite_store;
use postgres_storage_configuration::postgres_storage_configuration;
use sqlite_estate_configuration::sqlite_estate_configuration;
use wire_or_close::wire_or_close;

// ---------------------------------------------------------------------------
// Semantic recall wiring — one seam per backend, one wire body in GLK
// ---------------------------------------------------------------------------
// Every served estate gets its Corpus (attached-mode CorpusContentEngine over
// the LocusKit-backed adapter), the engine's shared dense VectorStore, the
// on_encoded encode rider, the provisioned embedding-provider activation and
// the eagerly mounted ingest queue from ONE place:
// `EstateCoordinator::wire_glk_substores` (GeniusLocusKit coordinator.rs). The
// modules below own only what differs per backend before that call: which
// `Storage` carries the sub-store tables, and whether the estate first takes
// the current layout (a new database, with the classifier's token) or the
// migration chain (an existing estate).
// ---------------------------------------------------------------------------
mod wire_glk;
mod wire_inmemory_semantic_recall;
mod wire_postgres_semantic_recall;
mod wire_sqlite_semantic_recall;
use wire_glk::wire_glk;
use wire_inmemory_semantic_recall::wire_inmemory_semantic_recall;
use wire_postgres_semantic_recall::wire_postgres_semantic_recall;
use wire_sqlite_semantic_recall::wire_sqlite_semantic_recall;
