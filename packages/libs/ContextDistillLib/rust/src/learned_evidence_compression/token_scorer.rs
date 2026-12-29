//! `TokenScorer`: the scorer a caller injects.

use super::llm_lingua_score_result::LLMLinguaScoreResult;
use super::token_score_request::TokenScoreRequest;
use super::token_score_result::TokenScoreResult;

pub trait TokenScorer: Send + Sync {
    fn count_budget_tokens(&self, _text:&str)->Result<Option<usize>,String> { Ok(None) }
    fn score_llmlingua(&self, _request:&TokenScoreRequest)->Result<Option<LLMLinguaScoreResult>,String> { Ok(None) }
    fn score(&self, request: &TokenScoreRequest) -> Result<TokenScoreResult, String>;
}
