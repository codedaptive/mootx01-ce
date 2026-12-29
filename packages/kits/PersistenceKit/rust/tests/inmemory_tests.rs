// In-memory backend tests for persistence-kit: schema management, row CRUD,
// predicates (equality, bitmask, LIKE), ordering, pagination, blob round-trip,
// audit log idempotence, observer notifications, generated columns,
// append-only tables, and introspection (StorageStats).

use persistence_kit::{
    inmemory::InMemoryStorage, AuditEvent, Column, ColumnDeclaration,
    IndexDeclaration, OrderClause, OrderDirection, SchemaDeclaration, Storage, StorageEvent,
    StoragePredicate, TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::TryRecvError;
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Primitives such as SimHash, Hamming distance, OR-reduce, Fingerprint256 ops,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-log fold,
// Bradley-Terry update, NMF, FFT and eigenvalue centrality are listed in
// docs/engineering/HARNESS_REFERENCE.md and already live in substrate-types,
// substrate-kernel, or substrate-ml. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
use substrate_types::hlc::HLC;
use uuid::Uuid;

use persistence_kit::{ColumnType, GeneratedColumn, GeneratedExpression};

use persistence_kit::StorageIntrospection;

use substrate_types::fingerprint256::Fingerprint256;

mod support;
mod rows;
mod predicates;
mod blobs_audit_observers;
mod generated_columns;
mod append_only;
mod introspection;
mod blob_json_comparators;
mod fingerprint_array_comparators;

use support::*;
