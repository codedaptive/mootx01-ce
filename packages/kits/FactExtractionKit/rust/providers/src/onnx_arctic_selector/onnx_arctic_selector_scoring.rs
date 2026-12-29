use super::head_scores::head_scores;
use super::OnnxArcticSelector;
use model_runtime_kit::RuntimeFailure;
use std::collections::BTreeMap;

const LENGTH: usize = 512;

impl OnnxArcticSelector {
    pub fn score_heads(&self, text: &str) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure> {
        let ids = self.tokenizer.ids(text)?;
        if ids.len() > LENGTH {
            return Err(RuntimeFailure::RequestLimitExceeded);
        }
        head_scores(&self.session.logits(&ids, self.tokenizer.pad_id(), LENGTH)?, self.width, &self.heads)
    }
}
