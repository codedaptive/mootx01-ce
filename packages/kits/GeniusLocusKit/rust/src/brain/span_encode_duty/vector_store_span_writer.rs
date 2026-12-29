// brain/span_encode_duty/vector_store_span_writer.rs — the production span
// writer: the estate's SynapseKit store.

use std::sync::Arc;

use synapsekit::vector_store::{SpanVectorInput, SpanVectorWrite, VectorStore};

use super::SpanVectorWriter;

pub struct VectorStoreSpanWriter {
    pub store: Arc<VectorStore>,
    /// `filed_at` (epoch milliseconds) for every span row written by this
    /// cycle: the signal's clock, never one read inside the duty.
    pub filed_at: i64,
}

impl SpanVectorWriter for VectorStoreSpanWriter {
    fn write_span_vectors(
        &self,
        item_id: &str,
        model_id: &str,
        model_version: &str,
        spans: &[SpanVectorInput],
    ) -> Result<(), String> {
        self.store
            .write_span_vectors(item_id, model_id, model_version, spans, self.filed_at)
            .map_err(|e| format!("{e:?}"))
    }
    fn write_span_vectors_batch(&self, writes: &[SpanVectorWrite]) -> Result<(), String> {
        self.store.write_span_vectors_batch(writes, self.filed_at).map_err(|e| format!("{e:?}"))
    }
    fn begin_batch(&self) -> Result<(), String> {
        self.store.begin_deferred_index().map_err(|e| format!("{e:?}"))
    }
    fn end_batch(&self) -> Result<(), String> {
        self.store.publish_resident_index().map_err(|e| format!("{e:?}"))
    }
}
