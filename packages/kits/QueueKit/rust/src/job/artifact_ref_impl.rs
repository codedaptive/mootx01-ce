// impl ArtifactRef: wire type tag and value.

use super::ArtifactRef;

impl ArtifactRef {
    pub fn type_tag(&self) -> &'static str {
        match self {
            ArtifactRef::FilePath(_) => "file_path",
            ArtifactRef::CommitHash(_) => "commit_hash",
            ArtifactRef::SignalFile(_) => "signal_file",
            ArtifactRef::TrajectoryStepId(_) => "trajectory_step_id",
        }
    }
    pub fn value(&self) -> &str {
        match self {
            ArtifactRef::FilePath(v)
            | ArtifactRef::CommitHash(v)
            | ArtifactRef::SignalFile(v)
            | ArtifactRef::TrajectoryStepId(v) => v,
        }
    }
}
