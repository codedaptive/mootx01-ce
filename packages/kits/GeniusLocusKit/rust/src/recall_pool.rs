//! The unionBest candidate pool: one slot per distinct candidate any lane
//! proposed (GENIUSLOCUSKIT_SPEC § The Ranker, Rows), bounded only by the
//! denial-of-service ceiling `RECALL_POOL_CEILING`. Admission is deterministic:
//! the same lane lists always admit the same set, drop the same ids in the same
//! order, and log the same line.
//!
//! The ceiling never binds in normal use (see `RECALL_POOL_CEILING` for the
//! arithmetic). When it does, the drop is deterministic and logged:
//!
//! 1. Lanes are walked in the fixed merge order locus, graph, bm25, hamming,
//!    dense.
//! 2. Within a lane: locus and graph in their rank order (both are rank
//!    lists already); bm25, hamming and dense by score descending under IEEE
//!    total order, ties by id ascending, so the order does not depend on how
//!    a store broke ties or on which port sorted.
//! 3. The first `ceiling` distinct ids are admitted; every later distinct id
//!    is dropped, in walk order. Nothing is dropped silently: the caller logs
//!    `log_line` and records the dropped count on the fetch.

mod admit_recall_pool;
mod recall_pool_admission;

pub use admit_recall_pool::admit_recall_pool;
pub use recall_pool_admission::RecallPoolAdmission;

#[cfg(test)]
mod recall_pool_tests;
