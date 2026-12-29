// Backend-agnostic conformance suite. Every backend produces identical observable
// results for the same fixture sequence.
//
// Each backend test module supplies a factory `Fn() -> Box<dyn Storage>`
// (a fresh, unopened storage) and calls `run_all(name, factory)`.
//
// Scope note: `run_all` drives the backend-universal groups (schema, the
// migration-ladder groups, multi-kit reads, row, predicate, blob, audit,
// generated-column, append-only, transaction). The vector group is exposed
// separately via `vector_fixtures`. PersistenceKit owns no k-NN
// engine; `vector_fixtures` asserts the storage-ACCOMMODATION
// contract — every backend round-trips, bulk-hydrates, counts, and deletes
// vector-payload rows through the general RowStore surface.

#![allow(dead_code)] // backend modules select the conformance helpers they exercise

mod bitmap_cast;
mod blob_audit;
mod count_grouped;
mod generated_append_only;
mod is_text;
mod ladder;
mod like;
mod like_support;
mod no_key;
mod no_key_support;
mod rows_predicates;
mod run_all;
mod schema_open;
mod support;
use support as conformance_support;
mod transaction;
mod vector;

pub use bitmap_cast::bitmap_cast;
pub use count_grouped::count_grouped_fixtures;
pub use is_text::is_text;
pub(crate) use ladder::{nine_operation_ladder_fixtures, populated_drop_fixtures, short_ladder_stamp_fixtures};
pub use run_all::run_all;
pub use support::Factory;
pub use vector::vector_fixtures;
