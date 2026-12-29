use std::collections::BTreeMap;

use model_runtime_kit::RuntimeFailure;

pub(super) trait ArcticHeadScorer: Send {
    fn score_heads(&self, text: &str) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure>;
    fn unload(&self);
}
