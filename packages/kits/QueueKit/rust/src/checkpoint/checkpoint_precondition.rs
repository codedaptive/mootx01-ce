// CheckpointPrecondition: what a row must hold for a commit write to apply.

/// What a row must hold for a `QueueCheckpointStore::commit` to apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckpointPrecondition {
    /// No check: the write lands whatever the row holds.
    None,
    /// The row's payload equals this value; `None` requires the row to be absent.
    Payload(Option<Vec<u8>>),
}
