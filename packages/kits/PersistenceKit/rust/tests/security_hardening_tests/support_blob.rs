//! Blob-observer fixtures: the two backends, the fixture, the no-change check.

use crate::common;
use common::ScratchDir;
use persistence_kit::observer::BlobChange;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::SqliteStorage;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;
use uuid::Uuid;

use super::support::*;

/// The backends the blob-notification tests run on. Every assertion in those
/// tests names the backend it ran on.
#[derive(Clone, Copy, Debug)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];

/// One storage handle for a backend. `_dir` is the SQLite scratch directory,
/// removed as the fixture drops, pass or fail.
pub(super) struct Fixture {
    // Dropped first, so the storage closes before its directory goes.
    pub(super) storage: Arc<dyn Storage>,
    _dir: Option<ScratchDir>,
}

/// A fresh storage for `backend`, with the simple schema open. The SQLite
/// file is new in its own scratch directory, so it opens plaintext with no
/// install key involved.
pub(super) fn fixture(backend: Backend) -> Fixture {
    let (storage, dir): (Arc<dyn Storage>, Option<ScratchDir>) = match backend {
        Backend::Sqlite => {
            let dir = ScratchDir::new("security-hardening");
            let path = dir.file("s.sqlite");
            let storage = SqliteStorage::new(EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
            ))
            .unwrap_or_else(|e| panic!("{backend:?}: open sqlite storage: {e:?}"));
            (Arc::new(storage), Some(dir))
        }
        Backend::InMemory => (Arc::new(make_storage()), None),
    };
    storage
        .open(&simple_schema())
        .unwrap_or_else(|e| panic!("{backend:?}: open schema: {e:?}"));
    Fixture { storage, _dir: dir }
}

/// Asserts that `rx` is a live blob subscription that received nothing for a
/// rolled-back write: only an empty, connected channel passes. A received
/// change fails, and so does a disconnected receiver, because a channel that
/// can deliver nothing proves nothing about non-delivery.
pub(super) fn assert_no_blob_change(rx: &Receiver<BlobChange>, backend: Backend, what: &str) {
    match rx.try_recv() {
        Err(TryRecvError::Empty) => {}
        Ok(change) => panic!(
            "{backend:?}: blob observer received a {what} from a rolled-back transaction: {change:?}"
        ),
        Err(TryRecvError::Disconnected) => panic!(
            "{backend:?}: blob observer is disconnected, so the absence of a {what} event proves nothing"
        ),
    }
}
