use super::{tiny_steps::TinySteps, OnnxTinyEngine};
use fact_extraction_kit::FactExtractionError;
use tokenizers::Tokenizer;

impl TinySteps for OnnxTinyEngine {
    fn capacity(&self) -> usize { self.geometry.maximum_tokens }
    fn prefill_tokens(&self) -> usize { self.geometry.prefill_tokens }
    fn cached(&self) -> &[u32] { &self.cached }
    fn tokenizer(&self) -> &Tokenizer { &self.tokenizer }
    fn stop_tokens(&self) -> &[u32] { &self.stop_tokens }
    fn maximum_new_tokens(&self) -> usize { self.maximum_new_tokens }

    fn prefill(&mut self, prompt: &[u32]) -> Result<Vec<f32>, FactExtractionError> {
        OnnxTinyEngine::prefill(self, prompt)
    }

    fn step(&mut self, token: u32, position: usize) -> Result<Vec<f32>, FactExtractionError> {
        OnnxTinyEngine::step(self, token, position)
    }
}
