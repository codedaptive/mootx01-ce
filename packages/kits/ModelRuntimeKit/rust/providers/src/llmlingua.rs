use context_distill_lib::learned_evidence_compression::{
    EvidenceSpan, TokenKeepScore, TokenScoreRequest, TokenScoreResult, TokenScorer,
    LLMLinguaScoreResult, LLMLinguaWordScore, LLMLinguaTokenizerFamily, llmlingua_force_tokens,
};
use model_runtime_kit::{
    check_xlm_tokenizer_pin, ModelPackageDescriptor, ModelRuntimeManager, RuntimeFailure, RuntimePriority,
    RuntimeReserveRequest, StructuredGenerationRequest,
};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};
use tokenizers::{Tokenizer, AddedToken, Decoder};
use crate::llmlingua_budget::LLMLinguaBudgetTokenizer;
use uuid::Uuid;

const MAX_TOKENS: usize = 512;
const RECIPE: &str = "llmlingua2-word-mean-v2";

mod dataset_delimiters;
mod llmlingua_runtime_token_scorer;
mod llmlingua_runtime_token_scorer_impl;
mod mapped_text;
mod mapped_text_impl;
mod score_output;
mod token_scorer_for_llmlingua_runtime_token_scorer;
mod token_windows;
mod word;
mod word_impl;
#[cfg(test)]
mod window_tests;

pub use llmlingua_runtime_token_scorer::LLMLinguaRuntimeTokenScorer;
use dataset_delimiters::dataset_delimiters;
use mapped_text::MappedText;
use score_output::ScoreOutput;
use token_windows::token_windows;
use word::Word;
