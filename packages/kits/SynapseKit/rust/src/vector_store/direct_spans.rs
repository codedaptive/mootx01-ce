//! Independent admitted Arctic span search over the existing serving rows.
use super::*;
use std::collections::{HashMap, HashSet};
use substrate_kernel::int8_vec::dot_query;

#[derive(Debug, Clone, PartialEq)]
pub struct SpanVectorHit {
    pub source_id: String,
    pub span_index: u32,
    pub start_word: usize,
    pub end_word: usize,
    pub content_version: String,
    pub score: f32,
    pub model_id: String,
    pub generation: i64,
}

impl VectorStore {
    /// Each admitted source contributes its best compatible serving span.
    /// Admission precedes top-k and no lexical candidate list is consulted.
    pub fn nearest_spans(&self, query_vector: &[f32], model_id: &str,
                         admitted: &HashSet<String>, current_versions: &HashMap<String, String>,
                         limit: usize)
                         -> Result<Vec<SpanVectorHit>, SynapseKitError> {
        if limit == 0 || query_vector.is_empty() || admitted.is_empty()
            || query_vector.iter().any(|value| !value.is_finite()) { return Ok(Vec::new()); }
        let _permit = self.admission.ordinary()?;
        let generation = self.serving_generation(model_id)?;
        let mut ids: Vec<_> = admitted.iter().map(String::as_str).collect();
        ids.sort_unstable();
        let mut best: HashMap<String, SpanVectorHit> = HashMap::new();
        for batch in ids.chunks(256) {
            let rows = self.span_vectors(batch, model_id)?;
            if self.serving_generation(model_id)? != generation {
                return Err(SynapseKitError::InvalidPayload("span generation changed during read".into()));
            }
            for &id in batch {
                let Some(spans) = rows.get(id) else { continue };
                for span in spans {
                    if current_versions.get(id).is_some_and(|version| version != &span.content_version) { continue; }
                    if span.int8.len() != query_vector.len() || !span.scale.is_finite()
                        || span.scale <= 0.0 { continue; }
                    let score = dot_query(query_vector, &span.int8, span.scale);
                    if !score.is_finite() { continue; }
                    let hit = SpanVectorHit {
                        source_id: id.to_string(), span_index: span.index,
                        start_word: span.start_word, end_word: span.end_word,
                        content_version: span.content_version.clone(), score,
                        model_id: model_id.to_string(), generation,
                    };
                    let replace = best.get(id).map_or(true, |old| {
                        score > old.score || (score == old.score && span.index < old.span_index)
                    });
                    if replace { best.insert(id.to_string(), hit); }
                }
            }
        }
        if self.serving_generation(model_id)? != generation {
            return Err(SynapseKitError::InvalidPayload("span generation changed during read".into()));
        }
        let mut ranked: Vec<_> = best.into_values().collect();
        ranked.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.source_id.cmp(&b.source_id)));
        ranked.truncate(limit);
        Ok(ranked)
    }
}
