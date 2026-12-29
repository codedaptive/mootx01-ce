//! Tests for CachingRowStore and CacheInvalidator.
//!
//! Cache-miss/hit and sensitivity tests prove cache behaviour by inserting a
//! row into the backing store, populating the cache via query, deleting directly
//! from backing (bypassing CachingRowStore), then querying again. A non-empty
//! second result proves a cache hit; an empty result proves miss or eviction.
//! Write-through (update/delete/upsert via CachingRowStore) and observer-driven
//! invalidation tests work differently: they mutate through the caching layer or
//! fire a change event and verify the cache is cleared without backing-store deletion.

mod cache_miss_hit;
mod invalidation;
mod lru_eviction;
mod parent_chain;
mod sensitivity_gate;
mod support;
mod temporal_key;
