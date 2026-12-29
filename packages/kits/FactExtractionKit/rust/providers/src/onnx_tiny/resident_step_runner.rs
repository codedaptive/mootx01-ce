use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{LoraAdapterBoundRequest, ResidentAdapterChoice};

pub trait ResidentStepRunner {
    fn kv_max(&self) -> usize;
    fn prefill_tokens(&self) -> usize;
    fn prefill(
        &mut self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice,
        ids: &[i32], mask: &[i32], position: i32,
    ) -> Result<Vec<f32>, FactExtractionError>;
    fn decode(
        &mut self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice,
        token: i32, mask: &[i32], cache_pos: i32,
    ) -> Result<Vec<f32>, FactExtractionError>;
}
