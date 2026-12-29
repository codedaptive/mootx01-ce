use super::load_judge::LoadJudge;
use super::FactJudgeLoader;
use crate::kept_load::KeptLoad;
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use std::sync::Arc;

pub(super) struct LazyFactJudge<L = FactJudgeLoader> {
    pub(super) loader: L,
    pub(super) loaded: KeptLoad<Arc<dyn FactJudge>>,
}

impl<L: LoadJudge> FactJudge for LazyFactJudge<L> {
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError> {
        self.loaded.get_or_load(|| self.loader.load_judge())?.judge(candidate, span_text, source)
    }
}
