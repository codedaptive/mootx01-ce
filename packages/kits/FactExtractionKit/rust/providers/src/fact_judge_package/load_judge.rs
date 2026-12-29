use fact_extraction_kit::{FactExtractionError, FactJudge};
use std::sync::Arc;

pub(super) trait LoadJudge: Send + Sync {
    fn load_judge(&self) -> Result<Arc<dyn FactJudge>, FactExtractionError>;
}
