use super::CrossEncoderTokenizer;
use crate::cross_encoder_judge_text::{
    claim, length_refusal, pack_chunks, padded_feed, split_sentences, CrossEncoderPromptFormat, CHUNK_TOKENS, PAIR_SPECIALS,
};
use crate::cross_encoder_scorer::CrossEncoderScorer;
use crate::kept_load::KeptLoad;
use fact_extraction_kit::{FactExtractionError, FactJudgeCandidate};
use model_runtime_kit::WalkFailure;
use std::path::Path;
use std::sync::Arc;

const NOT_A_PROBABILITY: &str = "cross-encoder judge: P(true) is not a probability";

type ScorerLoader = Box<dyn Fn() -> Result<Arc<dyn CrossEncoderScorer>, FactExtractionError> + Send + Sync>;

pub struct CrossEncoderJudge {
    tokenizer: CrossEncoderTokenizer,
    loader: ScorerLoader,
    scorer: KeptLoad<Arc<dyn CrossEncoderScorer>>,
    max_tokens: usize,
}

impl CrossEncoderJudge {
    /// A judge over a scorer already loaded.
    pub fn new(tokenizer: CrossEncoderTokenizer, scorer: Arc<dyn CrossEncoderScorer>, max_tokens: usize) -> Self {
        Self::lazy(tokenizer, move || Ok(scorer.clone()), max_tokens)
    }

    /// A judge whose scorer `loader` makes on the first chunk it scores.
    pub fn lazy(
        tokenizer: CrossEncoderTokenizer,
        loader: impl Fn() -> Result<Arc<dyn CrossEncoderScorer>, FactExtractionError> + Send + Sync + 'static,
        max_tokens: usize,
    ) -> Self {
        Self { tokenizer, loader: Box::new(loader), scorer: KeptLoad::new(), max_tokens }
    }

    pub fn load(
        model: &Path,
        tokenizer: &Path,
        max_tokens: usize,
        open: impl FnOnce(&Path) -> Result<Arc<dyn CrossEncoderScorer>, WalkFailure<FactExtractionError>>,
        verify: impl FnOnce() -> Result<(), WalkFailure<FactExtractionError>>,
    ) -> Result<Self, WalkFailure<FactExtractionError>> {
        let tokenizer = CrossEncoderTokenizer::load(tokenizer).map_err(WalkFailure::Failed)?;
        verify()?;
        Ok(Self::new(tokenizer, open(model)?, max_tokens))
    }

    fn scorer(&self) -> Result<Arc<dyn CrossEncoderScorer>, FactExtractionError> {
        self.scorer.get_or_load(&self.loader)
    }

    /// P(true) for `candidate` on `span_text`.
    pub fn score(&self, candidate: &FactJudgeCandidate, span_text: &str) -> Result<f64, FactExtractionError> {
        let claim_ids = self.tokenizer.encode(&claim(candidate));
        if let Some(reason) = length_refusal(claim_ids.len() + PAIR_SPECIALS, self.max_tokens) {
            return Err(FactExtractionError::InferenceFailed(reason));
        }
        let sentences = split_sentences(span_text, CrossEncoderPromptFormat::ChunkmaxV2);
        let mut best = 0.0f64;
        for chunk in pack_chunks(&sentences, CHUNK_TOKENS, |s| self.tokenizer.encode(s).len()) {
            let pair = self.tokenizer.pair_of(self.tokenizer.encode(&chunk), &claim_ids, self.max_tokens);
            let (input_ids, mask) = padded_feed(&pair, self.max_tokens, self.tokenizer.pad);
            let p = self.scorer()?.p_true(&input_ids, &mask)?;
            if !(0.0..=1.0).contains(&p) {
                return Err(FactExtractionError::InferenceFailed(NOT_A_PROBABILITY.into()));
            }
            best = best.max(p);
        }
        Ok(best)
    }
}
