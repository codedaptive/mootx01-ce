// brain/subject_backfill_wait.rs — the subject-backfill lane's wait after its
// producer answers `Unavailable`.
//
// Kept in memory, one record per open estate on the coordinator: the lane has
// no per-source checkpoint row to carry it, and a restart that loses a
// five-minute wait costs one early try.

mod subject_backfill_wait_millis;
#[allow(clippy::module_inception)]
mod subject_backfill_wait;

pub(crate) use subject_backfill_wait::SubjectBackfillWait;
pub(crate) use subject_backfill_wait_millis::SUBJECT_BACKFILL_WAIT_MILLIS;
