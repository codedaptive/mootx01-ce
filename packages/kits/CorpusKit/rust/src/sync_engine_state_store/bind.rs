use super::{operational, registry, Binding, CorpusSyncEngineKind, Entry};
use persistence_kit::{Storage, StorageResult};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Change a binding without retaining Storage. Dead weak entries are pruned before lookup,
/// and pointer identity is checked through Weak, so reopening cannot inherit a recycled address.
pub(crate) fn bind(storage: &Arc<dyn Storage>, kind: CorpusSyncEngineKind, next: Option<Binding>) -> StorageResult<Option<Binding>> {
    let mut entries = registry().lock().map_err(|_| operational("sync binding registry lock poisoned"))?;
    entries.retain(|entry| entry.storage.strong_count() > 0);
    let identity = Arc::downgrade(storage);
    let index = match entries.iter().position(|entry| entry.storage.ptr_eq(&identity)) {
        Some(index) => index,
        None => {
            entries.push(Entry { storage: identity, engines: BTreeMap::new() });
            entries.len() - 1
        }
    };
    Ok(match next {
        Some(binding) => entries[index].engines.insert(kind, binding),
        None => entries[index].engines.remove(&kind),
    })
}
