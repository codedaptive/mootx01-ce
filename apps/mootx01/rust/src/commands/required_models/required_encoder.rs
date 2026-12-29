use corpus_kit::encoder::EncoderModelSpec;
use corpus_kit_providers::hosting::{PAIR_SCORER_MODEL_ID, SPAN_ENCODER_MODEL_ID};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequiredEncoder {
    SpanEncoder,
    MiniLmSpanEncoder,
    PairScorer,
}

impl RequiredEncoder {
    pub fn of(name: &str) -> Option<RequiredEncoder> {
        match name {
            SPAN_ENCODER_MODEL_ID => Some(RequiredEncoder::SpanEncoder),
            PAIR_SCORER_MODEL_ID => Some(RequiredEncoder::PairScorer),
            _ if name == EncoderModelSpec::floor().model_id => Some(RequiredEncoder::MiniLmSpanEncoder),
            _ => None,
        }
    }
}
