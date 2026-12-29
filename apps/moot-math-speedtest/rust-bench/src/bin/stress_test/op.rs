#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    HammingDistanceBatch,
    SimhashBlockBatch,
    OrReduceBatch,
}
