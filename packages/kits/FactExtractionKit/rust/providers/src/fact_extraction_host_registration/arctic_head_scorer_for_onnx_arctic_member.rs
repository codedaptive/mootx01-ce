use std::collections::BTreeMap;

use model_runtime_kit::RuntimeFailure;

use super::arctic_head_scorer::ArcticHeadScorer;
use crate::onnx_arctic_member::OnnxArcticMember;

impl ArcticHeadScorer for OnnxArcticMember {
    fn score_heads(&self, text: &str) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure> {
        OnnxArcticMember::score_heads(self, text)
    }

    fn unload(&self) {
        OnnxArcticMember::unload(self);
    }
}
