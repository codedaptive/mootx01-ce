//! IncrementalReplicationSession: the session, its factory and its channel drains.

mod snapshot_dirty_rows;
mod sync;

use super::{BlobDirtyAccumulator, DirtySet};
use crate::observer::{BlobChange, StorageEvent, TableChange};
use crate::schema::SchemaDeclaration;
use crate::storage::Storage;
use std::collections::BTreeSet;
use std::sync::mpsc::Receiver;
use std::sync::Mutex;

// MARK: - IncrementalReplicationSession

/// An active incremental replication session for one source storage.
///
/// Lifecycle:
///   1. Create with `IncrementalReplicationSession::start`.
///   2. Keep alive while the process is running.
///   3. Call `sync` to push dirty rows to a destination.
///   4. Drop to release observer channel.
///
/// The session holds a `Receiver<TableChange>` per table. Before each sync
/// run, `drain_channels()` pulls all pending messages from every channel into
/// the DirtySet. This is the synchronous form of the async stream task.
///
/// Thread safety: `IncrementalReplicationSession` is `Send + Sync` because
/// all mutable state lives inside `Mutex`-guarded fields (`DirtySet.entries`,
/// `channels`).
pub struct IncrementalReplicationSession {
    pub dirty_set: DirtySet,
    /// Blob dirty accumulator: receives put/delete events from the blob observer.
    pub blob_dirty: BlobDirtyAccumulator,
    schema: SchemaDeclaration,
    /// One channel receiver per table subscribed via `observer.observe`.
    channels: Mutex<Vec<Receiver<TableChange>>>,
    /// Channel receiver for blob changes from `observer.observe_blobs()`.
    blob_channel: Mutex<Receiver<BlobChange>>,
}

impl IncrementalReplicationSession {
    // MARK: - Factory

    /// Start an incremental replication session on `source`.
    ///
    /// Subscribes to all schema-declared tables for insert, update, and delete
    /// events, and to blob events via `observe_blobs()`. Changes are accumulated
    /// in the session's DirtySet/BlobDirtyAccumulator until
    /// `sync(source, destination, from_cursor)` is called.
    pub fn start(source: &dyn Storage, schema: &SchemaDeclaration) -> Self {
        let dirty = DirtySet::new(schema);
        let mut channels: Vec<Receiver<TableChange>> = Vec::new();

        let observer = source.observer();
        for table in &schema.tables {
            let mut events = BTreeSet::new();
            events.insert(StorageEvent::Insert);
            events.insert(StorageEvent::Update);
            events.insert(StorageEvent::Delete);
            if let Ok(rx) = observer.observe(&table.name, events) {
                channels.push(rx);
            }
        }

        // SQLite, PostgreSQL and InMemory deliver live blob changes. Observers without blob
        // observation, such as NoOpObserver, return a disconnected receiver.
        // Those paths rely on a full snapshot on restart, as every backend does
        // after a process restart: observer channels do not persist changes.
        let blob_rx = observer.observe_blobs();

        IncrementalReplicationSession {
            dirty_set: dirty,
            blob_dirty: BlobDirtyAccumulator::new(),
            schema: schema.clone(),
            channels: Mutex::new(channels),
            blob_channel: Mutex::new(blob_rx),
        }
    }

    // MARK: - Channel drain

    /// Pull all pending TableChange messages from every subscribed channel into
    /// the DirtySet. Channels return `TryRecvError::Empty` when no messages are
    /// pending (normal) and `TryRecvError::Disconnected` when the sender is gone
    /// (storage closed — silently ignore, the session is torn down soon).
    pub fn drain_channels(&self) {
        use std::sync::mpsc::TryRecvError;
        let channels = self.channels.lock().unwrap();
        for rx in channels.iter() {
            loop {
                match rx.try_recv() {
                    Ok(change) => self.dirty_set.accumulate(&change),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => break,
                }
            }
        }
    }

    /// Pull all pending BlobChange messages from the blob channel into the
    /// BlobDirtyAccumulator. All persisted backends deliver live blob events.
    /// Disconnected receivers from no-op/custom observers are silently ignored.
    /// Full snapshots cover paths without observation and process downtime.
    pub fn drain_blob_channel(&self) {
        use std::sync::mpsc::TryRecvError;
        let rx = self.blob_channel.lock().unwrap();
        loop {
            match rx.try_recv() {
                Ok(change) => self.blob_dirty.accumulate(&change),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break,
            }
        }
    }
}
