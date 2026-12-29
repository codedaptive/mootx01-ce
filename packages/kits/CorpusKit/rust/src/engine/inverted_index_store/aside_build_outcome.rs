use crate::BM25ResidentIndex;

pub enum AsideBuildOutcome {
    Built(BM25ResidentIndex, u64),
    GaveWay,
    Busy,
    Refused,
}
