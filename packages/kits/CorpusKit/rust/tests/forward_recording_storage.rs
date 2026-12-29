//! In-memory storage recording what the inbound wrapper forwards: the forwarded `Storage` methods its tests check
//! (call and arguments), with the bulk options, index-drop windows and audit probe count kept for direct assertion.

mod storage_impl;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, BulkWriteOptions, EstateConfiguration, StorageResult, WalCheckpointResult};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use uuid::Uuid;

pub(super) struct ForwardRecordingStorage {
    inner: InMemoryStorage,
    options: Mutex<Vec<BulkWriteOptions>>,
    index_names: Mutex<Vec<Vec<String>>>,
    audit_answer: bool,
    checkpoint_answer: StorageResult<WalCheckpointResult>,
    audit_calls: AtomicUsize,
    pub(super) calls: Mutex<Vec<String>>,
}

impl ForwardRecordingStorage {
    pub(super) fn new() -> Self {
        Self::with_audit_answer(false)
    }

    pub(super) fn with_audit_answer(answer: bool) -> Self {
        Self {
            inner: InMemoryStorage::new(EstateConfiguration::new(
                Uuid::nil(),
                BackendConfiguration::InMemory,
            )),
            options: Mutex::new(Vec::new()),
            index_names: Mutex::new(Vec::new()),
            audit_answer: answer,
            checkpoint_answer: Ok(WalCheckpointResult { busy: true, log: 11, checkpointed: 7 }),
            audit_calls: AtomicUsize::new(0),
            calls: Mutex::new(Vec::new()),
        }
    }

    pub(super) fn with_checkpoint_answer(answer: StorageResult<WalCheckpointResult>) -> Self {
        Self { checkpoint_answer: answer, ..Self::new() }
    }

    pub(super) fn recorded(&self) -> Vec<BulkWriteOptions> {
        self.options.lock().unwrap().clone()
    }

    pub(super) fn recorded_index_names(&self) -> Vec<Vec<String>> {
        self.index_names.lock().unwrap().clone()
    }

    pub(super) fn audit_calls(&self) -> usize {
        self.audit_calls.load(Ordering::SeqCst)
    }
}
