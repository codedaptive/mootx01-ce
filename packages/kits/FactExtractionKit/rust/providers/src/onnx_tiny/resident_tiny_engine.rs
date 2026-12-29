use super::decode_mask::decode_mask;
use super::decode_step_ids::decode_step_ids;
use super::generate_tiny::generate_tiny;
use super::prefill_inputs::prefill_inputs;
use super::tiny_steps::TinySteps;
use super::tiny_stop_tokens::tiny_stop_tokens;
use super::ResidentStepRunner;
use fact_extraction_kit::{
    choose_template_adapter, FactExtractionError, TemplateAdapterChoice, TemplateAdapterLoader, TemplateAdapterTable,
};
use model_runtime_kit::{LoraAdapterBoundRequest, ResidentAdapterChoice};
use tokenizers::Tokenizer;
use uuid::Uuid;

pub struct ResidentTinyEngine<R: ResidentStepRunner> {
    runner: R,
    tokenizer: Tokenizer,
    stop_tokens: Vec<u32>,
    maximum_new_tokens: usize,
    table: TemplateAdapterTable,
    loader: Box<dyn TemplateAdapterLoader>,
    cached: Vec<u32>,
    cached_adapter: Option<(ResidentAdapterChoice, String)>,
}

impl<R: ResidentStepRunner> ResidentTinyEngine<R> {
    pub fn new(
        runner: R, tokenizer: Tokenizer, maximum_new_tokens: usize,
        table: TemplateAdapterTable, loader: Box<dyn TemplateAdapterLoader>,
    ) -> Self {
        let stop_tokens = tiny_stop_tokens(&tokenizer);
        Self {
            runner, tokenizer, stop_tokens, maximum_new_tokens, table, loader,
            cached: Vec::new(), cached_adapter: None,
        }
    }

    pub fn generate(
        &mut self, prompt: &str, template: &str, maximum_input_tokens: Option<usize>, deadline: Option<i64>,
    ) -> Result<String, FactExtractionError> {
        let adapter_id = match choose_template_adapter(template, &self.table, self.loader.as_ref()) {
            TemplateAdapterChoice::ServeBase => return self.generate_zero(prompt, maximum_input_tokens, deadline),
            TemplateAdapterChoice::Serve(id) => id,
            TemplateAdapterChoice::Unavailable(reason) => return Err(FactExtractionError::Unavailable(reason)),
        };
        self.generate_bound(prompt, ResidentAdapterChoice::Named, adapter_id, maximum_input_tokens, deadline)
    }

    pub fn generate_zero(
        &mut self, prompt: &str, maximum_input_tokens: Option<usize>, deadline: Option<i64>,
    ) -> Result<String, FactExtractionError> {
        self.generate_bound(prompt, ResidentAdapterChoice::Zero, "zero".into(), maximum_input_tokens, deadline)
    }

    fn generate_bound(
        &mut self, prompt: &str, adapter: ResidentAdapterChoice, adapter_id: String,
        maximum_input_tokens: Option<usize>, deadline: Option<i64>,
    ) -> Result<String, FactExtractionError> {
        if !matches!(&self.cached_adapter, Some((choice, id)) if *choice == adapter && *id == adapter_id) {
            self.cached.clear();
            self.cached_adapter = Some((adapter, adapter_id.clone()));
        }
        let request = LoraAdapterBoundRequest {
            request_id: Uuid::new_v4(), adapter_id, rendered_input: prompt.as_bytes().to_vec(),
            maximum_output_tokens: self.maximum_new_tokens, deadline_millis: deadline.unwrap_or(i64::MAX),
        };
        generate_tiny(&mut BoundSteps { engine: self, request, adapter }, prompt, maximum_input_tokens, deadline)
    }
}

struct BoundSteps<'a, R: ResidentStepRunner> {
    engine: &'a mut ResidentTinyEngine<R>,
    request: LoraAdapterBoundRequest,
    adapter: ResidentAdapterChoice,
}

impl<R: ResidentStepRunner> TinySteps for BoundSteps<'_, R> {
    fn capacity(&self) -> usize { self.engine.runner.kv_max() }
    fn prefill_tokens(&self) -> usize { self.engine.runner.prefill_tokens() }
    fn cached(&self) -> &[u32] { &self.engine.cached }
    fn tokenizer(&self) -> &Tokenizer { &self.engine.tokenizer }
    fn stop_tokens(&self) -> &[u32] { &self.engine.stop_tokens }
    fn maximum_new_tokens(&self) -> usize { self.engine.maximum_new_tokens }

    fn prefill(&mut self, prompt: &[u32]) -> Result<Vec<f32>, FactExtractionError> {
        let inputs = prefill_inputs(prompt, self.prefill_tokens())
            .ok_or_else(|| FactExtractionError::NeedsSubdivision("prompt exceeds the fixed prefill shape".into()))?;
        self.engine.cached.clear();
        let logits = self.engine.runner.prefill(&self.request, self.adapter, &inputs.ids, &inputs.mask, inputs.position)?;
        self.engine.cached.extend_from_slice(prompt);
        Ok(logits)
    }

    fn step(&mut self, token: u32, position: usize) -> Result<Vec<f32>, FactExtractionError> {
        let (id, slot) = decode_step_ids(token, position)?;
        let mask = decode_mask(position, self.capacity());
        let logits = self.engine.runner.decode(&self.request, self.adapter, id, &mask, slot)
            .inspect_err(|_| self.engine.cached.clear())?;
        self.engine.cached.truncate(position);
        self.engine.cached.push(token);
        Ok(logits)
    }
}

#[cfg(test)]
#[path = "resident_tiny_engine_tests.rs"]
mod tests;
