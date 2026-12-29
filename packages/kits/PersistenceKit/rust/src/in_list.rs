//! Bounded `IN (...)` lists: one statement per chunk of at most
//! [`IN_LIST_CHUNK_SIZE`] values.
//!
//! SQLite refuses a statement with more bound variables than its
//! `SQLITE_MAX_VARIABLE_NUMBER` (32,766 in current builds, 999 in older
//! ones), failing the whole call with "too many SQL variables". A
//! `StoragePredicate::In` built from a caller-supplied or data-sized list
//! therefore has to be split across statements. These helpers do the split
//! and merge the results, so a call site states the whole list and gets the
//! same answer a single unbounded statement would give.

mod chunk_predicate;
mod delete_in_chunks;
mod in_list_chunks;
mod query_in_chunks;
mod update_in_chunks;

pub use delete_in_chunks::delete_in_chunks;
pub use in_list_chunks::in_list_chunks;
pub use query_in_chunks::query_in_chunks;
pub use update_in_chunks::update_in_chunks;

/// Most values bound into one `IN (...)` list.
///
/// 900 stays under the oldest SQLite variable ceiling (999) and leaves
/// headroom for the other bound values a wrapping predicate adds (an
/// equality on a model id, a tombstone test, the audit values of an update).
/// Every chunked read in the kits uses this one bound so the two ports and
/// every call site agree.
pub const IN_LIST_CHUNK_SIZE: usize = 900;
