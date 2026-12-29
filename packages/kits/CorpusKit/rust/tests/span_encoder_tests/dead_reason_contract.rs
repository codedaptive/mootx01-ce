// codechi:test zut
use corpus_kit::encoder::{ProviderSpanEncoder, SpanEncoder};
use super::support::{spec, DeadReasonSpanInference};

#[test]
fn provider_span_encoder_forwards_dead_reason() {
    for (reason, expected) in [(None, None), (Some("m: dead since X".to_string()), Some("m: dead since X"))] {
        let encoder = ProviderSpanEncoder::new(spec(8, "", ""), Box::new(DeadReasonSpanInference(reason)), 1);
        assert_eq!(encoder.dead_reason().as_deref(), expected);
    }
}
