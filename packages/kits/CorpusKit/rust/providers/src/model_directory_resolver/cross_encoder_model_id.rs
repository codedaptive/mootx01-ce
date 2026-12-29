/// `CrossEncoderProfile::minilm_l6().model_id`, spelled as a constant so the
/// static tables (`known_tokenizer_hashes`, `file_sets`) can name it; pinned
/// equal by a test.
pub const CROSS_ENCODER_MODEL_ID: &str = "ms-marco-minilm-l6-cross-v1";
/// `CrossEncoderProfile::minilm_l6().tokenizer_hash`, likewise.
pub(super) const CROSS_ENCODER_TOKENIZER_HASH: &str =
    "07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3";
