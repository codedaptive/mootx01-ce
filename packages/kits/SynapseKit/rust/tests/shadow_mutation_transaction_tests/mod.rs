//! Shadow mutation transaction tests: the boundary
//! `with_shadow_mutation_transaction`, its session rows, the participants that
//! write SynapseKit tables inside it, and the admission controller that fences
//! ordinary operations while it is open.
//!
//! The setup lives in this folder's helper modules, which this file declares and
//! re-exports to the behaviour files (all but `tap_row_store`, `rig_reads` and
//! `rig_writes`, which are declared only): `fixtures` (payloads, the caller's table,
//! shared assertions), `tap` (the row log and its one-shot hooks), `tap_rows` and
//! `tap_row_store` (the logging row store), `held_observer`, `tap_storage` (the
//! storage decorator), `rig`, `rig_reads` and `rig_writes` (the rig, its read-backs
//! and its writes), `forwards` (every forward, participant, ordinary entry and
//! extension reader the behaviour files sweep) and `participants`. This file holds
//! the shared constants and types, and no tests.
//!
//! Each test is the Rust twin (R-14) of a Swift test of the Swift port's shadow
//! mutation transaction tests in Tests/SynapseKitTests/ and runs on SQLite (a
//! temp file) and on InMemory, unless its doc comment says otherwise.
//!
//! Only public seams are used. `TapStorage` forwards a real backend and wraps
//! every row store it vends, plain and transactional, in `TapRows`: each row
//! call is logged with its thread, and a test can arm a one-shot hook before or
//! after a call on a table, or before and after the outermost commit. Hooks
//! run off the worker. The observer is `HeldObserver`, a forwarding `vectors`
//! change stream a test can hold, release and replay, controlling delivery of
//! notifications without stopping worker ticks.

mod fixtures;
mod tap;
mod tap_rows;
mod tap_row_store;
mod held_observer;
mod tap_storage;
mod rig;
mod rig_reads;
mod rig_writes;
mod forwards;
mod participants;

mod reentrancy_refusals;
mod row_refusals;
mod admission;
mod close_and_errors;
mod participant_atomicity;
mod generation_participants;
mod commit_routing;
mod commit_publication;
mod recovery;

mod reentrancy_ownership;
mod row_boundary_refusals;
mod admission_fencing;
mod participant_failures;
mod owned_clear;
mod commit_counting;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

use engram_lib::Engram;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::dataset_store::DatasetStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::{
    BlobChange, DirtyChainEvent, StorageEvent, StorageObserver, TableChange,
};
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::{
    IsolationLevel, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageTransaction,
};
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use substrate_types::as_of_coordinate::AsOfCoordinate;
use substrate_types::hlc::HLC;
use synapsekit::{
    FloatMetric, SynapseKitError, VectorExactKey, VectorPayload, VectorPayloadInput,
    VectorRepresentationClaims, VectorRepresentationKey, VectorStore,
};
use uuid::Uuid;

use fixtures::*;
use tap::*;
use tap_rows::*;
use held_observer::*;
use tap_storage::*;
use rig::*;
use forwards::*;
use participants::*;

const MODEL: &str = "smt-model";
const OTHER_MODEL: &str = "smt-other";
const THIRD_MODEL: &str = "smt-third";
const HNSW_THRESHOLD: u32 = 5;
const FILED_AT: i64 = 1_700_000_000;
const NOW_MS: i64 = 1_700_000_000_000;
const CONSUMER: &str = "corpus";
const CALLER_TABLE: &str = "caller_tokens";
const TOKEN: &str = "reindex";
const WORKER_THREAD: &str = "synapse-commits";
const OWNED_TABLES: [&str; 4] = ["vectors", "vector_generations", "hnsw_graph", "vector_rep_claims"];
/// SPEC: an ordinary entry while a boundary is open.
const BUSY: &str = "vector store is inside a shadow mutation transaction";
/// SPEC: the boundary's error when a session operation was refused.
const REFUSED_ROLLBACK: &str = "shadow mutation transaction rolled back: a session operation was refused";

/// One durable row, by column name.
type Row = BTreeMap<String, TypedValue>;
/// A one-shot hook action. An `Err` fails the row call it fires on.
type Action = Box<dyn FnOnce() -> StorageResult<()> + Send>;
/// A value a hook hands back to its test.
type Slot<T> = Arc<Mutex<Option<T>>>;

#[derive(Clone, Copy, Debug)]
enum Backend {
    Sqlite,
    InMemory,
}

const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];
