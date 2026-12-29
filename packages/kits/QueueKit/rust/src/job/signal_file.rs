// SignalFile: the completion record written beside a done job.

use super::{ArtifactRef, JobId, ObservationStatus, HLC};

#[derive(Debug, Clone)]
pub struct SignalFile {
    pub job_id: JobId,
    pub status: ObservationStatus,
    pub artifacts: Vec<ArtifactRef>,
    pub completed_at: HLC,
}
