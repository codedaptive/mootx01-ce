//! InMemoryBlobStore: the in-memory blob store.

use super::state::State;
use crate::blob_store::BlobStore;
use crate::error::StorageResult;
use crate::observer::{BlobChange, BlobEvent, BlobObserverHub};
use crate::tx_coordinator::TxCoordinator;
use std::sync::{Arc, Mutex};

// ----- BlobStore -----

pub(super) struct InMemoryBlobStore {
    pub(super) state: Arc<Mutex<State>>,
    /// Blob observer hub for emitting put/delete events to incremental
    /// replication sessions.
    pub(super) blob_hub: Arc<BlobObserverHub>,
    /// Shared transaction owner: writes take a `WriteTurn` (see `InMemoryStorage::tx_coord`).
    pub(super) tx_coord: Arc<TxCoordinator>,
}

impl BlobStore for InMemoryBlobStore {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        let bytes_vec = bytes.to_vec();
        let in_txn = {
            let mut state = self.state.lock().unwrap();
            state.blobs.insert(key.to_string(), bytes_vec.clone());
            state.blob_table_exists = true;
            // Buffer the notification when inside a transaction.
            // The blob is written to the in-memory store but the transaction has not
            // committed; emitting now would deliver a phantom put to replication
            // sessions if the transaction is rolled back.
            let in_txn = state.in_transaction;
            if in_txn {
                state.pending_blob_events.push(BlobChange {
                    key: key.to_string(),
                    event: BlobEvent::Put,
                    bytes: Some(bytes_vec.clone()),
                });
            }
            in_txn
        };
        if !in_txn {
            self.blob_hub.emit(BlobChange {
                key: key.to_string(),
                event: BlobEvent::Put,
                bytes: Some(bytes_vec),
            });
        }
        Ok(())
    }
    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        Ok(self.state.lock().unwrap().blobs.get(key).cloned())
    }
    fn delete(&self, key: &str) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        let in_txn = {
            let mut state = self.state.lock().unwrap();
            state.blobs.remove(key);
            // Buffer the notification when inside a transaction.
            let in_txn = state.in_transaction;
            if in_txn {
                state.pending_blob_events.push(BlobChange {
                    key: key.to_string(),
                    event: BlobEvent::Delete,
                    bytes: None,
                });
            }
            in_txn
        };
        if !in_txn {
            self.blob_hub.emit(BlobChange {
                key: key.to_string(),
                event: BlobEvent::Delete,
                bytes: None,
            });
        }
        Ok(())
    }
    fn exists(&self, key: &str) -> StorageResult<bool> {
        Ok(self.state.lock().unwrap().blobs.contains_key(key))
    }
    fn size(&self, key: &str) -> StorageResult<Option<usize>> {
        Ok(self.state.lock().unwrap().blobs.get(key).map(|b| b.len()))
    }
    fn list_keys(&self) -> StorageResult<Vec<String>> {
        Ok(self.state.lock().unwrap().blobs.keys().cloned().collect())
    }
}
