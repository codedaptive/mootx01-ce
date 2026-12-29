//! Immutable standalone erasure facts. Each source/stamp pair has its own UUIDv5 key;
//! coverage, clock seeds and chunk incarnation identity consume the maximum held stamp
//! for the source. A duplicate delivery never rewrites a fact.

mod all_in;
mod corpus_erasure_store;
mod erasure_uuid;
mod folded_in;
mod key_predicate;
mod merge_into;
mod row_stamp;
mod stamp_in;
mod stored_fact;
#[cfg(test)]
mod tests;
mod write;

use all_in::all_in;
pub use corpus_erasure_store::CorpusErasureStore;
pub use erasure_uuid::erasure_uuid;
pub(crate) use folded_in::folded_in;
pub(crate) use key_predicate::key_predicate;
pub(crate) use merge_into::merge_into;
pub(crate) use row_stamp::row_stamp;
pub(crate) use stamp_in::stamp_in;
use stored_fact::stored_fact;
pub(crate) use write::Write;

pub(crate) const ERASURES_TABLE: &str = "corpus_erasures";
