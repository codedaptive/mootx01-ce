use super::{operational, registry, states_in, Binding, CorpusSyncEngineInitializationState, CorpusSyncEngineKind};
use persistence_kit::{RowStore, Storage, StorageResult};
use std::sync::Arc;

/// Validate all durable states before any erasure mutation. An intent remains retryable.
/// Inbound replay during public enable may use its initializing binding: the engine declares
/// its side schema before replay. Expunge requires the completed, instance-bound initialization.
pub(crate) fn initialized_engines_in(
    rows: &dyn RowStore,
    storage: &Arc<dyn Storage>,
    enabling: Option<CorpusSyncEngineKind>,
) -> StorageResult<Vec<CorpusSyncEngineKind>> {
    let states = states_in(rows)?;
    let mut entries = registry().lock().map_err(|_| operational("sync binding registry lock poisoned"))?;
    entries.retain(|entry| entry.storage.strong_count() > 0);
    let identity = Arc::downgrade(storage);
    let entry = entries.iter().find(|entry| entry.storage.ptr_eq(&identity));
    let mut initialized = Vec::new();
    for (kind, state) in states {
        if state == CorpusSyncEngineInitializationState::InitializationIntent {
            return Err(operational("sync initialization intent is unresolved; retry public initialization"));
        }
        match entry.and_then(|entry| entry.engines.get(&kind)) {
            Some(Binding::Ready) => {}
            Some(Binding::Initializing) if enabling == Some(kind) => {}
            _ => return Err(operational("sync side schema is not initialized on this storage instance")),
        }
        initialized.push(kind);
    }
    Ok(initialized)
}
