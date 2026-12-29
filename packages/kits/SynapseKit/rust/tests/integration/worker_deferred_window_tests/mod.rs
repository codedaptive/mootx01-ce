//! Integration tests (decision 281) for a commit worker and a deferred-index
//! window: a worker parked before admission must not install a committed
//! change inside a window that opens around it; publication installs it.
//!
//! Each case parks the real commit worker on its entry hold and releases it
//! through a barrier, waits on its tick probe, and runs over a storage
//! composition (InMemory under `TapStorage` and `HeldObserver`), so it is not a
//! unit test. The fixtures are private copies of the ones in the helper modules of
//! tests/shadow_mutation_transaction_tests/, trimmed to what these cases
//! reach: `TapStorage` forwards the backend and wraps every row store it vends
//! in `TapRows`, which logs whether each row call ran on the worker; `Tap`
//! can arm one hook after the worker's next committed transaction.
//! `HeldObserver` forwards the `vectors` change stream and can hold it.
//!
//! R-14 twins: `worker_scheduled_before_deferred_window_waits_for_publish`
//! twins the Swift test in
//! Tests/Integration/SynapseKitIntegrationTests/WorkerDeferredWindowTests.swift;
//! `worker_read_before_deferred_window_never_installs_inside_it` has no Swift
//! twin, as its doc comment says.

mod fixtures;
mod tap;
mod tap_row_store;
mod held_observer;
mod tap_storage;
mod rig;

mod deferred_window;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

use engram_lib::Engram;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::dataset_store::DatasetStore;
use persistence_kit::error::StorageResult;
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
use persistence_kit::EstateConfiguration;
use substrate_types::as_of_coordinate::AsOfCoordinate;
use synapsekit::{VectorPayload, VectorPayloadInput, VectorRepresentationClaims, VectorStore};
use uuid::Uuid;

use fixtures::*;
use tap::*;
use tap_row_store::*;
use held_observer::*;
use tap_storage::*;
use rig::*;

const MODEL: &str = "smt-model";
const HNSW_THRESHOLD: u32 = 5;
const FILED_AT: i64 = 1_700_000_000;
const CALLER_TABLE: &str = "caller_tokens";
const WORKER_THREAD: &str = "synapse-commits";

/// One durable row, by column name.
type Row = BTreeMap<String, TypedValue>;

#[derive(Clone, Copy, Debug)]
enum Backend {
    InMemory,
}
