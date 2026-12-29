//! The cross-encoder judge's renderings. The two share every step
//! (`cross_encoder_judge_text`) except where a line is cut into sentences.
//! Swift twin: `CrossEncoderPromptFormat`.
mod cross_encoder_prompt_format_impl;

/// A cross-encoder `prompt_format`, named by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossEncoderPromptFormat {
    /// `cross-encoder-nli-chunkmax-v1`: a line is cut only after `.`, `!` or
    /// `?` followed by white space.
    ChunkmaxV1,
    /// `cross-encoder-nli-chunkmax-v2`: v1's cuts, and also after `。`, `！`,
    /// `？` or `；` with or without white space (the lab's
    /// `(?<=[.!?])\s+|(?<=[。！？；])\s*`).
    ChunkmaxV2,
}
