use std::collections::BTreeMap;

use model_runtime_kit::RuntimeFailure;

use super::arctic_head_scorer::ArcticHeadScorer;
use crate::onnx_arctic_selector::OnnxArcticSelector;

impl ArcticHeadScorer for OnnxArcticSelector {
    fn score_heads(&self, text: &str) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure> {
        OnnxArcticSelector::score_heads(self, text)
    }

    fn unload(&self) {
        OnnxArcticSelector::unload(self);
    }
}
