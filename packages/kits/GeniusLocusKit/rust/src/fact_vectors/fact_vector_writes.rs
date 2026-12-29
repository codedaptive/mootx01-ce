#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FactVectorWrites {
    pub(crate) encoded: usize,
    pub(crate) failed: usize,
    pub(crate) last_attempted: Option<String>,
    pub(crate) gave_way: bool,
}
