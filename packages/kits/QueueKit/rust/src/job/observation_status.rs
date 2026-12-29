// ObservationStatus: a completed job's status on the wire.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObservationStatus {
    Running,
    Done,
    DoneWithConcerns,
    NeedsContext,
    Blocked,
}
