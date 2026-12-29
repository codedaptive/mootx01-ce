//! The format id of `CrossEncoderPromptFormat::ChunkmaxV1`.
/// `cross-encoder-nli-chunkmax-v1`, the id `CrossEncoderPromptFormat::id` returns
/// for `ChunkmaxV1` (the one mapping from format to id): the lab's JSON claim (`claim`) as the hypothesis, the span's sentences
/// packed into premise chunks, P(true) the maximum over the chunks.
pub const CROSS_ENCODER_PROMPT_FORMAT: &str = "cross-encoder-nli-chunkmax-v1";
