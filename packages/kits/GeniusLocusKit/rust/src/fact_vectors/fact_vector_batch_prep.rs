use locus_kit::kg_fact::KGFact;

#[derive(Debug, Clone, Default)]
pub(crate) struct FactVectorBatchPrep {
    pub(crate) reclaimed: usize,
    pub(crate) swept_failed: usize,
    pub(crate) pending: Vec<KGFact>,
    pub(crate) limit: usize,
    pub(crate) gave_way: bool,
}
