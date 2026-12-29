// ArtifactRef: one artifact a signal file names.

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArtifactRef {
    FilePath(String),
    CommitHash(String),
    SignalFile(String),
    TrajectoryStepId(String),
}
