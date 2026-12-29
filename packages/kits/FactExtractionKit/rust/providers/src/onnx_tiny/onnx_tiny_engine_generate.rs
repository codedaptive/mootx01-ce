use super::generate_tiny::generate_tiny;
use super::OnnxTinyEngine;
use fact_extraction_kit::FactExtractionError;

impl OnnxTinyEngine {
    pub(crate) fn generate_raw(&mut self, prompt: &str, maximum_input_tokens: usize,
                               deadline_unix_milliseconds: Option<i64>) -> Result<String, FactExtractionError> {
        self.generate_with_budget(prompt, Some(maximum_input_tokens), deadline_unix_milliseconds)
    }

    pub(super) fn generate_with_budget(&mut self, prompt: &str, maximum_input_tokens: Option<usize>,
                                       deadline: Option<i64>) -> Result<String, FactExtractionError> {
        generate_tiny(self, prompt, maximum_input_tokens, deadline)
    }
}
