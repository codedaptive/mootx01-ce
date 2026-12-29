//! The text a dead span-encoder lane carries as its cause; the lane-off line
//! and the drain detail show it. Twin of Swift `spanEncoderLaneCause(step:_:)`.

use corpus_kit::encoder::EncoderError;

/// The lane-off cause for a lane-fatal `error` met at `step`: the step, the
/// error's variant and CorpusKit's text for it.
pub(crate) fn span_encoder_lane_cause(step: &str, error: &EncoderError) -> String {
    match error {
        EncoderError::DeadlineExceeded(text) => format!("{step} deadline exceeded ({text})"),
        EncoderError::ModelDead(text) => format!("{step} model dead ({text})"),
        other => format!("{step} failed ({other})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_encoder_lane_cause_names_the_step_and_the_variant() {
        let rows = [
            ("encode", EncoderError::DeadlineExceeded("x".into()), "encode deadline exceeded (x)"),
            ("load", EncoderError::ModelDead("m".into()), "load model dead (m)"),
            ("bulk lane load", EncoderError::ModelDead("m".into()), "bulk lane load model dead (m)"),
            ("encode", EncoderError::LoadFailed("bad".into()), "encode failed (encoder load failed: bad)"),
        ];
        for (step, error, cause) in rows {
            assert_eq!(span_encoder_lane_cause(step, &error), cause, "{error:?}");
        }
    }
}
