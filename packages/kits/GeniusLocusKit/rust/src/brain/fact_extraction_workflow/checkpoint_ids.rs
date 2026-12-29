// The fact-extraction checkpoint streams and the checkpoint row IDs on them.

use queuekit::{JobId, StreamId};

use crate::brain::fact_extraction_duty::source_digest;

// `pub(crate)` (not module-private) so `EstateCoordinator::expunge`
// (coordinator/expunge.rs) can address a source's checkpoint row directly to delete
// it on expunge, without duplicating the stream name or the digest formula.
pub(crate) fn stream() -> StreamId {
    StreamId("fact-extraction-checkpoints".into())
}
pub(crate) fn work_id(source: &str) -> JobId {
    JobId(source_digest(&format!("fact-work-v1|{source}"))[..32].into())
}
/// The local checkpoint stream of staged results whose discard failed
/// (`FactDerivationAdapter::publishing_against_guarded_row`). Never synced.
pub(crate) fn undiscarded_stream() -> StreamId {
    StreamId("fact-extraction-undiscarded".into())
}
/// Checkpoint IDs are unique across streams, so the record carries its own
/// prefix.
pub(crate) fn undiscarded_job_id(result_id: &str) -> JobId {
    JobId(format!("fact-undiscarded:{result_id}"))
}
