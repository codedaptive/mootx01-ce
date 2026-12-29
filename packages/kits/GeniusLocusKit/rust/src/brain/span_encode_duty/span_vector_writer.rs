// brain/span_encode_duty/span_vector_writer.rs — where the duty writes span
// rows.

use synapsekit::vector_store::{SpanVectorInput, SpanVectorWrite};

/// Where the duty writes span rows; the production writer is the estate's
/// SynapseKit store (`VectorStoreSpanWriter`).
pub trait SpanVectorWriter: Send + Sync {
    fn write_span_vectors(
        &self,
        item_id: &str,
        model_id: &str,
        model_version: &str,
        spans: &[SpanVectorInput],
    ) -> Result<(), String>;
    /// The batch's writes are one publication: opened before the first
    /// drawer's write and closed after the last. The store stages the batch in
    /// its deferred window and pays one sidecar write and one index publication
    /// per batch, not one per drawer, since each publication scales with the
    /// resident array.
    fn begin_batch(&self) -> Result<(), String> {
        Ok(())
    }
    fn end_batch(&self) -> Result<(), String> {
        Ok(())
    }
    fn write_span_vectors_batch(&self, writes: &[SpanVectorWrite]) -> Result<(), String> {
        for write in writes {
            self.write_span_vectors(&write.item_id, &write.model_id, &write.model_version, &write.spans)?;
        }
        Ok(())
    }
}
