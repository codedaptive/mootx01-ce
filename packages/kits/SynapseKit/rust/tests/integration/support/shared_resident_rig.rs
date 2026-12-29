//! The shared resident recovery tests' rig: an InMemory estate behind
//! `ForeignCommitStorage`, a forwarding `Storage` whose observer is
//! `GatedObserver`, a forwarding `vectors` change stream that can hold, release
//! and report notifications. A successful transaction pumps the gate, then runs
//! the armed hook, so a test can act between a recovery's committed read and
//! its install. On top: the shared store from `VectorStore::shared_for`, the
//! base rows, the owed publication (a sidecar fault, or a committed window kept
//! open across a rolled-back caller transaction) and the served-rows check.
//! The tests are in tests/integration/racing_write_recovery_tests.rs.
//!
//! Its fixtures match those of tests/shared_resident_recovery_tests/, trimmed to
//! what the racing-write test reaches. The pieces are this module's children,
//! re-exported here: `fixtures`, `rows`, `gated_observer`, `foreign_commit_storage`
//! and `rig`.

mod fixtures;
mod rows;
mod gated_observer;
mod foreign_commit_storage;
mod rig;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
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
use persistence_kit::types::TypedValue;
use persistence_kit::{Column, EstateConfiguration, OrderClause, OrderDirection};
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{VectorPayloadInput, VectorStore};
use uuid::Uuid;

pub(crate) use fixtures::*;
pub(crate) use rows::*;
pub(crate) use gated_observer::*;
pub(crate) use foreign_commit_storage::*;
pub(crate) use rig::*;

pub(crate) const MODEL: &str = "minilm";
pub(crate) const VECTORS: &str = "vectors";
pub(crate) const VECTOR_ORDER: &[&str] = &["item_id", "vector_index", "model_id", "generation"];
pub(crate) const FILED_AT: i64 = 1_700_000_000;
const COMMITTED: usize = 8;
pub(crate) const RACING: &str = "racing";
pub(crate) const RACING_SEED: usize = 9_000;

/// Item to the engram index it must serve.
type Expected = BTreeMap<String, usize>;
/// Rows to write: item and the engram index it stores.
type Items = Vec<(String, usize)>;
/// One durable row, by column name.
type Row = BTreeMap<String, TypedValue>;
/// A one-shot action run after the next successful storage transaction.
type AfterNext = Box<dyn FnOnce(&ForeignCommitStorage) -> StorageResult<()> + Send>;
