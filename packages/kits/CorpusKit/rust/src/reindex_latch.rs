//! A counts hop requires a durable rebuild request before invalidating counts.
//! With LocusKit, a set flag survives claim and completion until a successful
//! rebuild clears it. Without a manifest, a pending or claimed marker suffices:
//! after the hop commits, the counts version itself prevents another enqueue.

mod latch_constants;
pub(crate) mod reindex_is_owed;
mod reindex_marker_job;
mod reindex_required;

pub use latch_constants::{REINDEX_MANIFEST_KEY, REINDEX_STREAM_ID};
pub use reindex_required::reindex_required;
