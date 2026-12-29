//! Corpus-facing direct Arctic reader over existing Synapse serving rows.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use synapsekit::{SpanVectorHit, SynapseKitError, VectorStore};

pub struct ArcticSpanReader { vectors: Arc<VectorStore> }

impl ArcticSpanReader {
    pub fn new(vectors: Arc<VectorStore>) -> Self { Self { vectors } }

    pub fn read(&self, query_vector: &[f32], model_id: &str,
                admitted_source_versions: &HashMap<String, String>, limit: usize)
                -> Result<Vec<SpanVectorHit>, SynapseKitError> {
        let admitted: HashSet<String> = admitted_source_versions.keys().cloned().collect();
        self.vectors.nearest_spans(query_vector, model_id, &admitted,
            admitted_source_versions, limit)
    }
}
