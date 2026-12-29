use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use persistence_kit::Storage;

use super::InvertedIndexStore;

fn registry() -> &'static Mutex<HashMap<usize, Weak<InvertedIndexStore>>> {
    static REGISTRY: OnceLock<Mutex<HashMap<usize, Weak<InvertedIndexStore>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

impl InvertedIndexStore {
    pub(crate) fn shared_for(storage: &Arc<dyn Storage>) -> Arc<Self> {
        let key = Arc::as_ptr(storage) as *const () as usize;
        let mut stores = registry().lock().unwrap_or_else(PoisonError::into_inner);
        stores.retain(|_, store| store.strong_count() > 0);
        if let Some(store) = stores.get(&key).and_then(Weak::upgrade) {
            return store;
        }
        let store = Arc::new(Self::new(Arc::clone(storage)));
        stores.insert(key, Arc::downgrade(&store));
        store
    }
}
