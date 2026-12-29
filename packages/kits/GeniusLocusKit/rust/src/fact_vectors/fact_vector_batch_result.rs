#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FactVectorBatchResult {
    pub encoded: usize,
    pub reclaimed: usize,
    pub failed: usize,
    pub gave_way: bool,
}
