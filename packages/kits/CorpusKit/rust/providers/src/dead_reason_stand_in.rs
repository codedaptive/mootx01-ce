use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderModelSpec, PairScorer, SpanEncoder};

pub(crate) struct DeadReasonStandIn(pub(crate) Option<String>);

impl SpanEncoder for DeadReasonStandIn {
    fn spec(&self) -> &EncoderModelSpec { unreachable!() }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, EncoderError> { unreachable!() }
    fn encode_spans(&self, _: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> { unreachable!() }
    fn dead_reason(&self) -> Option<String> { self.0.clone() }
}

impl PairScorer for DeadReasonStandIn {
    fn profile(&self) -> &CrossEncoderProfile { unreachable!() }
    fn backend(&self) -> &str { unreachable!() }
    fn score(&self, _: &str, _: &[&str]) -> Result<Vec<f32>, EncoderError> { unreachable!() }
    fn dead_reason(&self) -> Option<String> { self.0.clone() }
}
