//! R-14 public-API tests for the hot tier a caching storage hands its row
//! stores (pk-cache-invalidator-order items 6-9, Rust port).
//!
//! Every test uses only the public surface: `Storage::row_store`,
//! `Storage::transaction`, and `CachingRowStore::{new, query, invalidate}`.
//! The backend cases run on SQLite and InMemory. PostgreSQL is not provisioned
//! in this zone, so no PostgreSQL case runs here.
//!
//! The tests pin three rules:
//! - A commit is visible at once through a row-store handle the caller already
//!   holds. The transaction evicts the shared cache on commit.
//! - A rollback leaves no uncommitted row in any cache. The transaction evicts
//!   on rollback too, from its own change list.
//! - A read that is in flight when a write invalidates its key admits nothing.
//!   This is the generation guard on the miss/admit path.

mod support;
mod racing_backing_support;
mod commit_and_rollback;
mod generation_guard;
