use fact_extraction_kit::FactExtractionError;
use tokenizers::Tokenizer;

pub(super) trait TinySteps {
    fn capacity(&self) -> usize;
    fn prefill_tokens(&self) -> usize;
    fn cached(&self) -> &[u32];
    fn tokenizer(&self) -> &Tokenizer;
    fn stop_tokens(&self) -> &[u32];
    fn maximum_new_tokens(&self) -> usize;
    fn prefill(&mut self, prompt: &[u32]) -> Result<Vec<f32>, FactExtractionError>;
    fn step(&mut self, token: u32, position: usize) -> Result<Vec<f32>, FactExtractionError>;
}
