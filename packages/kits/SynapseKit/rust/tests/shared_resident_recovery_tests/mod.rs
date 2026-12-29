//! Live resident recovery on a shared VectorStore (SPEC B-3a, R-313, S-280).
//!
//! The setup lives in this folder's helper modules, which this file declares and
//! re-exports to the behaviour files: `fixtures` (payloads and item sets), `rows`
//! (row reads, serving checks, staging and shadows), `gated_observer`,
//! `foreign_commit_storage` (the storage decorator) and `rig`. This file holds the
//! shared constants and types, and no tests.
//!
//! Each test covers its recovery matrix. Only public seams are used:
//! `VectorStore::shared_for` (one store per
//! storage object), the InMemory backend, and `ForeignCommitStorage`, a forwarding `Storage`
//! defined in `foreign_commit_storage`. Its `observer()` is `GatedObserver`, a forwarding
//! `StorageObserver` over PersistenceKit's own `vectors` change stream that can hold,
//! release and redeliver
//! notifications on a script. The gate is driven at transaction boundaries, where the
//! InMemory backend has already emitted a commit's notifications, so nothing sleeps and
//! nothing waits on a callback.
//!
//! A publication owed by a failed sidecar write is injected with a real filesystem fault: a
//! directory where the sidecar file goes. Memory-only cases instead keep a committed deferred
//! window open across caller staging and rollback; rollback itself creates no publication debt.

mod fixtures;
mod rows;
mod gated_observer;
mod foreign_commit_storage;
mod rig;

mod publish_recovery;
mod racing_commits;
mod shadow_recovery;

mod nonbinary_staging_recovery;
mod retired_generation_recovery;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use engram_lib::Engram;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::dataset_store::DatasetStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::{
    BlobChange, DirtyChainEvent, StorageEvent, StorageObserver, TableChange,
};
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{
    IsolationLevel, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageTransaction,
};
use persistence_kit::types::{StorageRow, TypedValue};
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, OrderClause, OrderDirection, ResidencyHint,
    SqliteStorage,
};
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{
    FloatMetric, VectorExactKey, VectorKind, VectorPayloadInput, VectorRecordKey, VectorStore,
};
use uuid::Uuid;

use fixtures::*;
use rows::*;
use gated_observer::*;
use foreign_commit_storage::*;
use rig::*;

const MODEL: &str = "minilm";
const SHADOW_MODEL: &str = "shadow-model";
const VECTORS: &str = "vectors";
const VECTOR_ORDER: &[&str] = &["item_id", "vector_index", "model_id", "generation"];
const FILED_AT: i64 = 1_700_000_000;
const COMMITTED: usize = 8;
const SHADOW_ROWS: usize = 3;
const LATE: &str = "late";
const LATE_SEED: usize = 9_500;

/// Item to the engram index it must serve.
type Expected = BTreeMap<String, usize>;
/// Rows to write: item and the engram index it stores.
type Items = Vec<(String, usize)>;
/// One durable row, by column name.
type Row = BTreeMap<String, TypedValue>;
/// A one-shot action run after the next successful storage transaction.
type AfterNext = Box<dyn FnOnce(&ForeignCommitStorage) -> StorageResult<()> + Send>;
