use super::{GliclassRuntimeShape, GliclassWindowScorer, PromptTokens};
use model_runtime_kit::RuntimeFailure;
use tokenizers::Tokenizer;

pub struct GliclassRuntimeBackend {
    pub(super) scorer: Option<Box<dyn GliclassWindowScorer>>,
    pub(super) tokenizer: Tokenizer,
    pub(super) shape: GliclassRuntimeShape,
    pub(super) tokens: PromptTokens,
    pub(super) text_features: bool,
}

impl GliclassRuntimeBackend {
    pub fn with_scorer(
        tokenizer: Tokenizer,
        shape: GliclassRuntimeShape,
        text_features: bool,
        scorer: Box<dyn GliclassWindowScorer>,
    ) -> Result<Self, RuntimeFailure> {
        Ok(Self { scorer: Some(scorer), tokens: PromptTokens::read(&tokenizer)?, tokenizer, shape, text_features })
    }
}
