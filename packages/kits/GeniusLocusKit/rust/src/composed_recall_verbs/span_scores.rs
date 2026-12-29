// EstateCoordinator::span_scores: the best span cosine of each id from resident span vectors.

use std::collections::HashMap;

use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;
use crate::span_rerank::{self, SpanRerankInput};
use crate::verbs::lexicon::VerbError;

use super::ids::distinct_ids;

/// A span-read failure as the verb surface reports it.
fn span_failure(verb: &str, error: span_rerank::SpanRerankError) -> VerbDispatchError {
    VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb: verb.to_string(), reason: error.to_string() })
}

/// A CorpusKit tombstone-read failure as the verb surface reports it.
fn tombstone_failure(verb: &str, error: corpus_kit::CorpusKitError) -> VerbDispatchError {
    VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
        verb: verb.to_string(),
        reason: format!("CorpusKit tombstone read failed: {error}"),
    })
}

impl EstateCoordinator {
    /// The best span cosine of each of `ids` against `query`, from resident
    /// span vectors: the registered span encoder's query vector, the ids'
    /// span rows under its model (one read), and the rerank stage's arithmetic
    /// (`span_rerank::score`), the reads and math the union-best span column
    /// uses. No body is read. An id with no span rows under the model is
    /// absent, and so is a CorpusKit-tombstoned id. `None` when no span rerank
    /// source is registered for the estate, or its span-encoder lane is dead
    /// for this open (`span_rerank_source`): the span column cannot be read. An empty
    /// query or id list reads nothing and returns an empty map.
    pub fn span_scores(
        &self,
        handle: &EstateHandle,
        ids: &[String],
        query: &str,
    ) -> Result<Option<HashMap<String, f64>>, VerbDispatchError> {
        if !self.registry().contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        self.estate_for_verb(handle)?;
        let Some(source) = self.span_rerank_source(handle) else { return Ok(None) };
        let ids = distinct_ids(ids);
        if ids.is_empty() || query.is_empty() {
            return Ok(Some(HashMap::new()));
        }
        let vector = source.encoder.encode_query(query).map_err(|e| span_failure("spanScores", e))?;
        if vector.is_empty() {
            return Ok(Some(HashMap::new()));
        }
        // Tombstoned drawers leave the ids before their span rows are read, so
        // they score as absent, as an id with no span rows does. The ids are
        // caller-supplied units, not a read this kit has already filtered.
        let ids = self.live_content_filter(handle).live_ids(ids).map_err(|e| tombstone_failure("spanScores", e))?;
        if ids.is_empty() {
            return Ok(Some(HashMap::new()));
        }
        let rows = source
            .store
            .span_vectors(&ids, source.encoder.model_id())
            .map_err(|e| span_failure("spanScores", e))?;
        // The stage's head carries a lexical rank for its tie order; here the
        // rank is the id's position, and the result is keyed by id, so the
        // stage's order never reaches the caller.
        let head: Vec<SpanRerankInput> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| SpanRerankInput { item_id: id.clone(), bm25_rank: i + 1 })
            .collect();
        Ok(Some(
            span_rerank::score(&head, &vector, &rows)
                .into_iter()
                .map(|hit| (hit.item_id, f64::from(hit.cosine)))
                .collect(),
        ))
    }
}
