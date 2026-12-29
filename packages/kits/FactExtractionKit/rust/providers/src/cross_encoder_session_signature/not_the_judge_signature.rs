//! `NOT_THE_JUDGE_SIGNATURE`, the refusal text of `check_session_signature`.

/// The refusal for any other signature (`InvalidRequest`).
pub const NOT_THE_JUDGE_SIGNATURE: &str = "cross-encoder judge model is not input_ids, attention_mask -> p_true";

#[cfg(test)]
#[path = "not_the_judge_signature_tests.rs"]
mod tests;
