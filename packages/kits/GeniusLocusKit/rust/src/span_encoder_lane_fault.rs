use corpus_kit::encoder::EncoderError;

/// True exactly for `EncoderError::DeadlineExceeded` and
/// `EncoderError::ModelDead`, decided by the variant, never the text.
pub(crate) fn is_lane_fatal(error: &EncoderError) -> bool {
    matches!(error, EncoderError::DeadlineExceeded(_) | EncoderError::ModelDead(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_lane_fatal_holds_for_the_two_final_variants_only() {
        let rows = [
            (EncoderError::DeadlineExceeded("encode".into()), true),
            (EncoderError::ModelDead("load".into()), true),
            (EncoderError::ModelUnavailable("model dead".into()), false),
            (EncoderError::TokenizerMismatch { expected: "a".into(), actual: "b".into() }, false),
            (EncoderError::LoadFailed("deadline exceeded".into()), false),
            (EncoderError::InferenceFailed("x".into()), false),
            (EncoderError::EngineRefused("x".into()), false),
        ];
        for (error, fatal) in rows {
            assert_eq!(is_lane_fatal(&error), fatal, "{error:?}");
        }
    }
}
