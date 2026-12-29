use fact_extraction_kit::FactJudge;
use std::sync::Arc;

pub struct FactJudgeRuntimeBackend {
    pub(super) judge: Option<Arc<dyn FactJudge>>,
}

impl FactJudgeRuntimeBackend {
    pub fn new(judge: Arc<dyn FactJudge>) -> Self { Self { judge: Some(judge) } }
}
