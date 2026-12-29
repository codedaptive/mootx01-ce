//! The shadow mutation worker tests' rig: a SQLite (temp file) or InMemory
//! estate behind `TapStorage`, which forwards the backend and wraps every row
//! store it vends in `TapRows`; each row call is logged in `Tap` with whether
//! the commit worker made it, and a plain call then moves the backend's
//! `vectors` notifications through the `HeldObserver` of
//! tests/integration/support/held_observer.rs; `on_worker` is in
//! tests/integration/support/on_worker.rs, `impl Tap` in
//! tests/integration/support/tap.rs and `Rig::top` in
//! tests/integration/support/rig_top.rs. On top: the store, the payload
//! fixtures, the boundary call and the polling wait the tests share. The tests
//! are in tests/integration/shadow_mutation_worker_tests.rs.
//!
//! The pieces are this module's children, re-exported here: `fixtures`, `tap_rows`,
//! `tap_row_store`, `tap_storage` and `rig`.

mod fixtures;
mod tap_rows;
mod tap_row_store;
mod tap_storage;
mod rig;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use engram_lib::Engram;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::dataset_store::DatasetStore;
use persistence_kit::error::StorageResult;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::{
    IsolationLevel, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageTransaction,
};
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use substrate_types::as_of_coordinate::AsOfCoordinate;
use synapsekit::{SynapseKitError, VectorPayload, VectorPayloadInput, VectorRepresentationClaims, VectorStore};
use uuid::Uuid;

use super::held_observer::HeldObserver;

pub(crate) use fixtures::*;
pub(crate) use tap_rows::*;
pub(crate) use tap_row_store::*;
pub(crate) use tap_storage::*;
pub(crate) use rig::*;

pub(crate) const MODEL: &str = "smt-model";
pub(crate) const OTHER_MODEL: &str = "smt-other";
const HNSW_THRESHOLD: u32 = 5;
const FILED_AT: i64 = 1_700_000_000;
const CALLER_TABLE: &str = "caller_tokens";

/// One durable row, by column name.
type Row = BTreeMap<String, TypedValue>;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Backend {
    Sqlite,
    InMemory,
}

pub(crate) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];
