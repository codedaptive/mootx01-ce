//! `TokenScorer` for `UnavailableTokenScorer`: every call fails with its reason.
use context_distill_lib::learned_evidence_compression::{TokenScorer, TokenScoreRequest, TokenScoreResult, LLMLinguaScoreResult};
use super::unavailable_token_scorer::UnavailableTokenScorer;

impl TokenScorer for UnavailableTokenScorer {
    fn count_budget_tokens(&self,_text:&str)->Result<Option<usize>,String> {Err(self.reason.clone())}
    fn score_llmlingua(&self,_request:&TokenScoreRequest)->Result<Option<LLMLinguaScoreResult>,String> {Err(self.reason.clone())}
    fn score(&self,_request:&TokenScoreRequest)->Result<TokenScoreResult,String> {Err(self.reason.clone())}
}
