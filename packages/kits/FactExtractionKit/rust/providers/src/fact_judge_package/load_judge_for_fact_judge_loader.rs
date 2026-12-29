use super::load_judge::LoadJudge;
use super::FactJudgeLoader;
use fact_extraction_kit::{FactExtractionError, FactJudge};
use std::sync::Arc;

impl LoadJudge for FactJudgeLoader {
    fn load_judge(&self) -> Result<Arc<dyn FactJudge>, FactExtractionError> { self.load().map_err(super::cross_encoder_walk_failure::cross_encoder_walk_failure) }
}
