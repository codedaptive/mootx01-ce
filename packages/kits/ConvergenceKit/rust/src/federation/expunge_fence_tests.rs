// expunge_fence_tests.rs
//
// The Federation expunge fence (S-259), the Rust twin of Swift's
// `FederationExpungeFenceTests`. A fence is a durable (table, row key) entry in
// `_fed_outbound_fence`, written by `fed_outbound_fence_entries` inside the caller's
// transaction. A fenced key is never appended to `_fed_outbox`: the observer and
// `enqueue` check the fence in the same transaction as the append. A push re-checks
// the fence before each peer handoff, drops fenced records from its batch, deletes
// their queued rows, and re-signs the survivors. A fence read or delete error fails
// the push with TransportFailure before that peer's handoff; earlier sends stand.
//
// Tests exercise the fence write and public engine paths, inspecting the relay,
// storage rows and receipts. A gate holds a thread at a storage operation or an
// authorizer call until the test opens it. Barrier waits are bounded so a missing
// production hook does not leave the barrier waiting indefinitely.

use super::*;
use crate::engine::SyncEngine;
use crate::outbound_authorization::OutboundSyncAuthorizing;
use crate::pairing::HyperplaneFamilySpec;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, Column, ColumnDeclaration, ColumnType, EstateConfiguration, IsolationLevel,
    OrderClause, RowHandle, RowStore, SchemaDeclaration, SqliteStorage, Storage, StorageError,
    StoragePredicate, StorageResult, StorageRow, StorageTransaction, TableDeclaration, TypedValue,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Condvar;
use std::thread;
use std::time::Duration;

mod enqueue_transaction;
mod erasure_race;
mod errors;
mod fence_write;
mod fenced_writes;
mod fixtures;
mod probe;
mod push_filter;
mod push_handoffs;
mod relay;
