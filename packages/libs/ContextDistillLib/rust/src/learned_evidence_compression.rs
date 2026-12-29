//! Optional, query-time token-score reconstruction over attributed sources.
//! The caller supplies the deterministic projection for the deterministic strategy
//! and every fallback, plus Unix epoch milliseconds for scorer deadlines. The engine
//! never reads the wall clock; a provider cannot write storage or replace the source.

mod scorer_deadline_allowance_millis;
mod evidence_span;
mod evidence_span_impl;
mod attributed_evidence_block;
mod attributed_evidence_block_impl;
mod compression_strategy;
mod preservation_policy;
mod compression_status;
mod compression_request;
mod compression_request_impl;
mod token_score_request;
mod token_keep_score;
mod token_score_result;
mod llm_lingua_tokenizer_family;
mod llm_lingua_word_score;
mod llm_lingua_score_result;
mod token_scorer;
mod compression_result;
mod units;
mod source_protection_spans;
mod recall_protection_spans;
mod overlap;
mod valid;
mod budget_count;
mod receipt;
mod fallback;
mod compress;
mod llmlingua_force_tokens;
mod llmlingua_decode_tokens;
mod llmlingua_project;

#[cfg(test)]
mod tests;

pub use scorer_deadline_allowance_millis::SCORER_DEADLINE_ALLOWANCE_MILLIS;
pub use evidence_span::EvidenceSpan;
pub use attributed_evidence_block::AttributedEvidenceBlock;
pub use compression_strategy::CompressionStrategy;
pub use preservation_policy::PreservationPolicy;
pub use compression_status::CompressionStatus;
pub use compression_request::CompressionRequest;
pub use token_score_request::TokenScoreRequest;
pub use token_keep_score::TokenKeepScore;
pub use token_score_result::TokenScoreResult;
pub use llm_lingua_tokenizer_family::LLMLinguaTokenizerFamily;
pub use llm_lingua_word_score::LLMLinguaWordScore;
pub use llm_lingua_score_result::LLMLinguaScoreResult;
pub use token_scorer::TokenScorer;
pub use compression_result::CompressionResult;
pub use source_protection_spans::source_protection_spans;
pub use recall_protection_spans::recall_protection_spans;
pub use compress::compress;
pub use llmlingua_force_tokens::llmlingua_force_tokens;
pub use llmlingua_decode_tokens::llmlingua_decode_tokens;
pub use llmlingua_project::llmlingua_project;
