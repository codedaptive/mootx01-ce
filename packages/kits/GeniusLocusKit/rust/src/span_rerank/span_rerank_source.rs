// SpanRerankSource: the per-estate registration the coordinator reads.

use std::sync::Arc;

use super::{SpanRerankEncoding, SpanVectorReading};

/// The per-estate registration the coordinator reads: the encoder, the span
/// rows, and the head size (`encoder_head`, sheet §7).
pub struct SpanRerankSource {
    pub encoder: Arc<dyn SpanRerankEncoding>,
    pub store: Arc<dyn SpanVectorReading>,
    pub head: usize,
}
