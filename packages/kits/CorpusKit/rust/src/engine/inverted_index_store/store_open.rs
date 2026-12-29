use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Condvar, Mutex};

use persistence_kit::{BackendConfiguration, Storage, StorageResult};

use super::InvertedIndexStore;
use crate::error::CorpusKitResult;
use crate::open_current_schemas::open_current_schemas;
use crate::schema_profile::inverted_index_declaration;

impl InvertedIndexStore {
    pub(super) fn new(storage: Arc<dyn Storage>) -> Self {
        InvertedIndexStore {
            ledger_owner: format!("{}/{}", storage.configuration().estate_id, uuid::Uuid::new_v4()),
            ledger: persistence_kit::ResidentMemoryLedger::shared(),
            counts: Mutex::new(None),
            refused: std::sync::atomic::AtomicBool::new(false),
            refused_token: AtomicU64::new(0),
            cold_build_lock: Mutex::default(),
            cold_build_done: Default::default(),
            drop_pending: Default::default(),
            schedulers: Mutex::default(),
            storage,
            resident: Mutex::new(None),
            sessions: Mutex::default(),
            sessions_changed: Condvar::new(),
            aside_log: Mutex::new(None),
            #[cfg(feature = "test-seams")]
            aside_build_hold: Mutex::new(None),
            next_token: AtomicU64::new(1),
            durable_commits: AtomicU64::new(0),
        }
    }

    pub fn open_for_storage(storage: &Arc<dyn Storage>) -> CorpusKitResult<Arc<Self>> {
        open_current_schemas(storage.as_ref(), &[inverted_index_declaration()], &[])?;
        Ok(Self::shared_for(storage))
    }

    pub fn open_readonly_for_storage(storage: &Arc<dyn Storage>) -> StorageResult<Arc<Self>> {
        if matches!(storage.configuration().backend, BackendConfiguration::Sqlite { .. }) {
            let rows = storage.row_store();
            rows.query_projected("iix_termfreqs", &["term", "item_id", "freq"], None, &[], Some(1), None)?;
            rows.query_projected("iix_doclens", &["item_id", "length"], None, &[], Some(1), None)?;
        }
        Ok(Self::shared_for(storage))
    }
}
