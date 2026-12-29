//! `BulkSpanEncoderSlot`: what an estate's bulk lanes hold for their own span encoder when
//! `encoder.bulk_compute_unit` differs from `encoder.compute_unit`.

use std::sync::Arc;

use corpus_kit::encoder::SpanEncoder;

pub(crate) enum BulkSpanEncoderSlot {
    Loaded(Arc<dyn SpanEncoder>),
    Failed { failures: u32, retry_at_millis: i64 },
}
