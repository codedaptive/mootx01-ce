//! `LLMLinguaScoreResult`: an LLMLingua scorer's answer for one block.

use super::llm_lingua_tokenizer_family::LLMLinguaTokenizerFamily;
use super::llm_lingua_word_score::LLMLinguaWordScore;

#[derive(Clone, Debug)]
pub struct LLMLinguaScoreResult {
    pub package_id: String, pub tokenizer_id: String,
    pub family: LLMLinguaTokenizerFamily, pub words: Vec<LLMLinguaWordScore>,
}
