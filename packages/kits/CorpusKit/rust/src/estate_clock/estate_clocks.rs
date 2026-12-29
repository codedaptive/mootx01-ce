// estate_clocks.rs: `EstateClocks`, its per-storage registry and `EstateClocks::shared`.

use super::ChunkClock;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::Storage;
use std::{collections::HashMap, sync::{Arc, Mutex, OnceLock, Weak}};
use substrate_types::hlc::HLCGenerator;

struct Entry {
    storage: Weak<dyn Storage>,
    clocks: Arc<EstateClocks>,
}

pub(crate) struct EstateClocks {
    pub(super) chunk: Mutex<ChunkClock>,
    pub(super) queue: Mutex<HLCGenerator>,
}

fn registry() -> &'static Mutex<HashMap<usize, Entry>> {
    static REGISTRY: OnceLock<Mutex<HashMap<usize, Entry>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn storage_key(storage: &Arc<dyn Storage>) -> usize {
    // Drop the vtable half: identity is the storage object, not its codegen unit.
    Arc::as_ptr(storage) as *const () as usize
}

impl EstateClocks {
    pub(crate) fn shared(storage: &Arc<dyn Storage>) -> CorpusKitResult<Arc<Self>> {
        let key = storage_key(storage);
        let mut entries = registry().lock().map_err(|_| CorpusKitError::StoreUnavailable("estate clock registry lock poisoned".into()))?;
        // Liveness without upgrade(): a temporary strong reference could be the
        // last one, dropping a Storage while the registry lock is held. Dead entries
        // go before the lookup, so a reused storage address never finds a stale clock.
        entries.retain(|_, entry| entry.storage.strong_count() > 0);
        if let Some(entry) = entries.get(&key) {
            return Ok(Arc::clone(&entry.clocks));
        }
        let clocks = Arc::new(Self {
            chunk: Mutex::new(ChunkClock { seed: None, generator: None, pending_floor: None }),
            queue: Mutex::new(HLCGenerator::new(1)),
        });
        entries.insert(key, Entry { storage: Arc::downgrade(storage), clocks: Arc::clone(&clocks) });
        Ok(clocks)
    }
}
