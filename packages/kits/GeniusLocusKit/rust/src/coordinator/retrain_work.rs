use super::*;

pub(crate) struct RetrainWork {
    pub(crate) corpus: Arc<CorpusContentEngine>,
    pub(crate) open: EstateOpenReader,
    pub(crate) budget: corpus_kit::RetrainingBudget,
    pub(crate) span: DerivedRebuildSpanToken,
    pub(crate) observer: Option<RebuildProgressObserver>,
    pub(crate) now: i64,
}
