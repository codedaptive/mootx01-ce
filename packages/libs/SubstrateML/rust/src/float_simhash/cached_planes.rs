// float_simhash/cached_planes.rs
//
// `cached_planes`: The plane set for (`seed`, `dim`), generated once and reused.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use substrate_types::float_simhash_planes::FloatSimHashPlanes;

use super::plane_cache_limit::PLANE_CACHE_LIMIT;
use super::planes;

/// The plane set for (`seed`, `dim`), generated once and reused.
///
/// Generating it draws 256 x `dim` SplitMix64 values (about half a million for
/// a 2048-dimension Random Indexing vector) and costs more than the projection
/// it feeds, so a per-call rebuild dominated whole-estate re-embeds. The planes
/// are a pure function of (seed, dim), so a cached copy is bit-identical to a
/// fresh one.
pub(super) fn cached_planes(seed: u64, dim: usize) -> Arc<FloatSimHashPlanes> {
    type PlaneCache = Mutex<HashMap<(u64, usize), Arc<FloatSimHashPlanes>>>;
    static CACHE: OnceLock<PlaneCache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().unwrap().get(&(seed, dim)) {
        return hit.clone();
    }
    // Built outside the lock so concurrent first calls for other keys are not
    // serialized behind the generation; a duplicate build is harmless.
    let fresh = Arc::new(planes(seed, dim));
    let mut guard = cache.lock().unwrap();
    if guard.len() >= PLANE_CACHE_LIMIT {
        guard.clear();
    }
    guard.insert((seed, dim), fresh.clone());
    fresh
}
