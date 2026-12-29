#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RootRebuildFinish {
    Cleared,
    NotCleared,
    Discarded,
}
