#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TopologySnapshotOutcome {
    ReadFailed,
    WriteFailed,
    Written(String),
}
