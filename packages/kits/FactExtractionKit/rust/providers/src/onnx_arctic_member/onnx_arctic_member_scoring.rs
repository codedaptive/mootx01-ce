use super::category_probabilities::category_probabilities;
use super::OnnxArcticMember;
use model_runtime_kit::RuntimeFailure;
use std::collections::BTreeMap;

impl OnnxArcticMember {
    pub fn score_heads(&self, text: &str) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure> {
        let ids = self.tokenizer.ids(text)?;
        if ids.len() > self.length {
            return Err(RuntimeFailure::RequestLimitExceeded);
        }
        let logits = self.session.logits(&ids, self.tokenizer.pad_id(), self.length)?;
        let probabilities = category_probabilities(&logits, self.columns.clone(), self.temperature)?;
        let categories = self.labels.iter().cloned().zip(probabilities).collect();
        Ok(BTreeMap::from([("categories".to_string(), categories)]))
    }
}
