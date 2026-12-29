use super::*;

/// Native Microsoft LLMLingua-2 preprocessing and mean-subword scoring.
/// Source coordinates survive force-token aliases and tokenizer normalization.
pub struct LLMLinguaRuntimeTokenScorer {
    pub(super) manager: Arc<ModelRuntimeManager>, pub(super) descriptor: ModelPackageDescriptor,
    pub(super) tokenizer: Tokenizer, pub(super) owner_id: String, pub(super) budget: Option<LLMLinguaBudgetTokenizer>,
}
