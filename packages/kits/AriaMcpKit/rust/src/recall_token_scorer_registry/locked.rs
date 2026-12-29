//! `locked`: the registry's process-wide slot map, locked; the three registry functions share it.
use std::{collections::HashMap,sync::{Arc,Mutex,MutexGuard,OnceLock,PoisonError}};
use context_distill_lib::learned_evidence_compression::TokenScorer;
use genius_locus_kit::EstateHandle;

fn slots()->&'static Mutex<HashMap<EstateHandle,Arc<dyn TokenScorer>>> {
    static SLOTS:OnceLock<Mutex<HashMap<EstateHandle,Arc<dyn TokenScorer>>>>=OnceLock::new();
    SLOTS.get_or_init(||Mutex::new(HashMap::new()))
}
/// The slot map, locked. A thread that panicked while holding the lock left a
/// map with whole entries only (each operation is one insert, lookup or
/// remove), so a poisoned lock is taken over rather than propagated: an estate
/// host's stop path must be able to clear its slot after any panic.
pub(super) fn locked()->MutexGuard<'static,HashMap<EstateHandle,Arc<dyn TokenScorer>>> {
    slots().lock().unwrap_or_else(PoisonError::into_inner)
}
