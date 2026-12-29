use super::CorpusProviderTrainDuty;
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::store_unavailable::store_unavailable;
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, SqliteStorage, Storage};
use queuekit::{PersistenceKitBackend, QueueKit};
use std::sync::{Arc, LazyLock, Mutex, Weak};

impl CorpusProviderTrainDuty {
    /// Open the queue sibling without requiring an Arc engine or starting the
    /// encode and BM25 workers. The caller drives this stream explicitly.
    pub(crate) fn mount(storage: &Arc<dyn Storage>) -> CorpusKitResult<Self> {
        let cfg = storage.configuration();
        let sibling: Arc<dyn Storage> = if matches!(cfg.backend, BackendConfiguration::Sqlite { .. }) {
            let config = cfg.queue_sibling("queue.sqlite")
                .map_err(|e| store_unavailable("provider train queue sibling", e))?;
            Arc::new(SqliteStorage::new(config)
                .map_err(|e| store_unavailable("provider train queue open", e))?)
        } else {
            transient_sibling(storage)?
        };
        PersistenceKitBackend::open_schema(sibling.as_ref())
            .map_err(|e| store_unavailable("provider train queue schema", e))?;
        Ok(Self { queue: QueueKit::new(PersistenceKitBackend::new(sibling)) })
    }
}

// A transient sibling has no filename to reopen. Retain it between enqueue
// and drain by storage identity, without keeping the estate itself alive.
fn transient_sibling(storage: &Arc<dyn Storage>) -> CorpusKitResult<Arc<dyn Storage>> {
    type Entry = (Weak<dyn Storage>, Arc<dyn Storage>);
    static SIBLINGS: LazyLock<Mutex<Vec<Entry>>> = LazyLock::new(|| Mutex::new(Vec::new()));
    let mut siblings = SIBLINGS.lock().map_err(|_| {
        CorpusKitError::StoreUnavailable("provider train queue registry lock poisoned".into())
    })?;
    siblings.retain(|(owner, _)| owner.strong_count() > 0);
    let key = Arc::downgrade(storage);
    if let Some((_, sibling)) = siblings.iter().find(|(owner, _)| owner.ptr_eq(&key)) {
        return Ok(Arc::clone(sibling));
    }
    let sibling: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(storage.configuration().estate_id));
    siblings.push((key, Arc::clone(&sibling)));
    Ok(sibling)
}
