// SynapseSpanVectorReader: SynapseKit's span rows as the stage reads them.

use std::collections::HashMap;
use std::sync::Arc;

use super::{
    SpanRerankError, SpanRerankVector, SpanVectorReading, StrictSpanRerankSnapshot, StrictSpanRerankVector,
};

/// SynapseKit's span rows as the stage reads them (sheet §3 rows, serving
/// generation only). Generic reads remain tolerant; the strict receipt path
/// additionally preserves content versions, malformed rows, and generation.
pub struct SynapseSpanVectorReader(pub Arc<synapsekit::vector_store::VectorStore>);

impl SpanVectorReading for SynapseSpanVectorReader {
    fn is_strict_synapse_authority(&self) -> bool {
        true
    }

    fn span_vectors(
        &self,
        item_ids: &[String],
        model_id: &str,
    ) -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError> {
        let refs: Vec<&str> = item_ids.iter().map(String::as_str).collect();
        let rows = self
            .0
            .span_vectors(&refs, model_id)
            .map_err(|e| SpanRerankError(format!("{e:?}")))?;
        Ok(rows
            .into_iter()
            .map(|(id, rows)| {
                let rows = rows
                    .into_iter()
                    .map(|r| SpanRerankVector {
                        index: r.index,
                        int8: r.int8,
                        scale: r.scale,
                        start_word: r.start_word,
                        end_word: r.end_word,
                        content_version: r.content_version,
                    })
                    .collect();
                (id, rows)
            })
            .collect())
    }

    fn strict_span_vectors(
        &self,
        item_ids: &[String],
        model_id: &str,
    ) -> Result<HashMap<String, Vec<StrictSpanRerankVector>>, SpanRerankError> {
        let refs: Vec<&str> = item_ids.iter().map(String::as_str).collect();
        let rows = self
            .0
            .span_vectors(&refs, model_id)
            .map_err(|e| SpanRerankError(format!("{e:?}")))?;
        Ok(rows
            .into_iter()
            .map(|(id, rows)| {
                let rows = rows
                    .into_iter()
                    .map(|r| StrictSpanRerankVector {
                        vector: SpanRerankVector {
                            index: r.index,
                            int8: r.int8,
                            scale: r.scale,
                            start_word: r.start_word,
                            end_word: r.end_word,
                            content_version: r.content_version.clone(),
                        },
                        content_version: r.content_version,
                    })
                    .collect();
                (id, rows)
            })
            .collect())
    }

    fn strict_span_vector_snapshot(
        &self,
        item_ids: &[String],
        model_id: &str,
    ) -> Result<StrictSpanRerankSnapshot, SpanRerankError> {
        let refs: Vec<&str> = item_ids.iter().map(String::as_str).collect();
        let snapshot = self
            .0
            .strict_span_vector_snapshot(&refs, model_id)
            .map_err(|e| SpanRerankError(format!("{e:?}")))?;
        let rows = snapshot
            .rows
            .iter()
            .map(|(id, rows)| {
                let rows = rows
                    .iter()
                    .map(|row| StrictSpanRerankVector {
                        vector: SpanRerankVector {
                            index: row.index,
                            int8: row.int8.clone(),
                            scale: row.scale,
                            start_word: row.start_word,
                            end_word: row.end_word,
                            content_version: row.content_version.clone(),
                        },
                        content_version: row.content_version.clone(),
                    })
                    .collect();
                (id.clone(), rows)
            })
            .collect();
        Ok(StrictSpanRerankSnapshot {
            model_id: snapshot.model_id,
            serving_generation: snapshot.serving_generation,
            rows,
            malformed_rows: snapshot.malformed_rows,
        })
    }

    fn revalidates_strict_span_vector_snapshot(
        &self,
        snapshot: &StrictSpanRerankSnapshot,
    ) -> Result<bool, SpanRerankError> {
        let receipt = synapsekit::StrictSpanVectorSnapshot {
            model_id: snapshot.model_id.clone(),
            serving_generation: snapshot.serving_generation,
            rows: Default::default(),
            malformed_rows: Vec::new(),
        };
        self.0
            .revalidates_strict_span_vector_snapshot(&receipt)
            .map_err(|e| SpanRerankError(format!("{e:?}")))
    }
}
