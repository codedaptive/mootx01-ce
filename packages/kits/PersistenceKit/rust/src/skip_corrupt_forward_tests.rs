//! The wrapping row stores forward `query_skip_corrupt` to the store they wrap
//! (PERSISTENCEKIT_SPEC § lenient scan), so the backing store's per-row skip
//! runs instead of the trait default, which drops the whole scan when the
//! strict read raises on one row. `CachingRowStore` never caches the lenient
//! result.
//!
//! The projected reads (`query_projected` and `query_projected_skip_corrupt`)
//! are forwarded the same way (PERSISTENCEKIT_SPEC I-3b): the backing store
//! decodes only the named columns, so a wrapper must not answer a projection
//! with a full read, which would decode an unreadable cell the projection does
//! not name. `CachingRowStore` admits no projected result to its cache.

mod lenient_scan;
mod projected_read;
mod projected_support;
mod support;
