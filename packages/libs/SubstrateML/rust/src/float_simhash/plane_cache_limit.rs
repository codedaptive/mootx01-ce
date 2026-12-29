// float_simhash/plane_cache_limit.rs
//
// `PLANE_CACHE_LIMIT`: Most (seed, dim) plane sets held at once; the cache is dropped wholesale past
// it so a caller sweeping many dimensions cannot grow it without bound.

/// Most (seed, dim) plane sets held at once; the cache is dropped wholesale
/// past it so a caller sweeping many dimensions cannot grow it without bound.
pub(super) const PLANE_CACHE_LIMIT: usize = 8;
