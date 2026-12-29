//! What `registered_span_encoder` hands out while an estate's span-encoder
//! lane is off: it keeps the dead model's spec and cause, and refuses every
//! encoding without touching a model. Twin of Swift `DeadSpanEncoderLane`.

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};

/// A span encoder whose lane is off: `encode_query` and `encode_spans` fail
/// with `EncoderError::ModelDead(cause)` at once, and `compute_placement` is
/// `None` (nothing is loaded).
pub(crate) struct DeadSpanEncoderLane {
    pub(crate) spec: EncoderModelSpec,
    /// Why the lane went off, as written in the lane-off line.
    pub(crate) cause: String,
}

impl SpanEncoder for DeadSpanEncoderLane {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }

    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Err(EncoderError::ModelDead(self.cause.clone()))
    }

    fn encode_spans(&self, _spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Err(EncoderError::ModelDead(self.cause.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_span_encoder_lane_refuses_every_encoding_with_its_cause() {
        let lane = DeadSpanEncoderLane { spec: EncoderModelSpec::floor(), cause: "encode model dead (x)".into() };
        let refused = EncoderError::ModelDead("encode model dead (x)".into());
        assert_eq!(lane.encode_query("q"), Err(refused.clone()));
        assert_eq!(lane.encode_spans(&["a", "b"]), Err(refused));
        assert!(lane.compute_placement().is_none());
        assert_eq!(lane.spec().model_id, EncoderModelSpec::floor().model_id);
    }
}
