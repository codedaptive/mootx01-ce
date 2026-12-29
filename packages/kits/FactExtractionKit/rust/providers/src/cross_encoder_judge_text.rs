//! The renderings `cross-encoder-nli-chunkmax-v1` and `-v2`
//! (`CrossEncoderPromptFormat`): how the cross-encoder judge cuts a span into
//! premise chunks and scores a claim against them, exactly as the model lab's
//! `shared/common/checker_text.py` (`split_sentences`, `pack_chunks`) and
//! `shared/coreai/export_bonsai_judges.py` (`ce_case`, `ce_feed`, `ce_score`)
//! do. The two formats differ only in the sentence splitter. Pure string and
//! number work over a token `count`; the tokenizer and the model are
//! `cross_encoder_judge`'s.
//! Swift twin: `CrossEncoderJudgeText` in
//! `Sources/FactExtractionKitProviders/CrossEncoderJudgeText.swift`; both are pinned by
//! `Tests/Conformance/cross_encoder_judge_v1.json`, `cross_encoder_tokenizer_edges_v1.json`
//! and `cross_encoder_tokenizer_edges_v2.json`.
pub use crate::cross_encoder_prompt_format::CrossEncoderPromptFormat;

mod chunk_tokens;
mod claim;
mod cross_encoder_prompt_format;
mod cross_encoder_prompt_format_v2;
mod length_refusal;
mod pack_chunks;
mod padded_feed;
mod pair_specials;
mod split_sentences;
#[cfg(test)]
mod tests;

pub use chunk_tokens::CHUNK_TOKENS;
pub use claim::claim;
pub use cross_encoder_prompt_format::CROSS_ENCODER_PROMPT_FORMAT;
pub use cross_encoder_prompt_format_v2::CROSS_ENCODER_PROMPT_FORMAT_V2;
pub use length_refusal::length_refusal;
pub use pack_chunks::pack_chunks;
pub use padded_feed::padded_feed;
pub use pair_specials::PAIR_SPECIALS;
pub use split_sentences::split_sentences;
