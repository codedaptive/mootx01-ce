//! `RuntimeAccountedSpanEncoder`: a span encoder holding its allocation lease.

use corpus_kit::encoder::{ComputePlacement, EncoderError, EncoderModelSpec, SpanEncoder};

use super::RuntimeModelAllocationLease;

pub(crate) struct RuntimeAccountedSpanEncoder {
    base: Box<dyn SpanEncoder>,
    _allocation: RuntimeModelAllocationLease,
}

impl RuntimeAccountedSpanEncoder {
    pub(crate) fn new(base: Box<dyn SpanEncoder>, allocation: RuntimeModelAllocationLease) -> Self {
        Self {
            base,
            _allocation: allocation,
        }
    }
}

impl SpanEncoder for RuntimeAccountedSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        self.base.spec()
    }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        self.base.encode_query(text)
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.base.encode_spans(spans)
    }
    fn compute_placement(&self) -> Option<ComputePlacement> {
        self.base.compute_placement()
    }
    fn dead_reason(&self) -> Option<String> {
        self.base.dead_reason()
    }
}
