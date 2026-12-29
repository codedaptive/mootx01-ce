#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BM25RebuildOutcome {
    Busy,
    Swapped,
    GaveWay,
    Refused,
    ReplayFailed,
    NotNeeded,
}
