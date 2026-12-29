// container_centroid_fold.rs: `ContainerCentroidFold`, the folds from sources and from children.

use super::{ContainerCentroid, ContainerCentroidError};
use std::collections::HashMap;

pub struct ContainerCentroidFold;

impl ContainerCentroidFold {
    pub fn from_sources(node_id: &str, model_id: &str, generation: i64,
        source_spans: &HashMap<String, Vec<Vec<f32>>>) -> Result<ContainerCentroid, ContainerCentroidError> {
        let mut ids: Vec<_> = source_spans.keys().collect();
        ids.sort();
        let mut sum = Vec::<f32>::new();
        let mut span_count = 0;
        let mut distinct_source_count = 0;
        for id in ids {
            let vectors = &source_spans[id];
            if vectors.is_empty() { continue; }
            distinct_source_count += 1;
            for vector in vectors {
                if vector.is_empty() || vector.iter().any(|value| !value.is_finite()) {
                    return Err(ContainerCentroidError::InvalidVector);
                }
                if sum.is_empty() { sum.resize(vector.len(), 0.0); }
                if sum.len() != vector.len() { return Err(ContainerCentroidError::IncompatibleSpace); }
                for (target, value) in sum.iter_mut().zip(vector) { *target += *value; }
                span_count += 1;
            }
        }
        Ok(ContainerCentroid { node_id: node_id.into(), model_id: model_id.into(),
            generation, sum, span_count, distinct_source_count })
    }

    pub fn parent(node_id: &str, children: &[ContainerCentroid])
        -> Result<Option<ContainerCentroid>, ContainerCentroidError> {
        let Some(first) = children.first() else { return Ok(None); };
        let mut sorted: Vec<_> = children.iter().collect();
        sorted.sort_by(|a, b| a.node_id.cmp(&b.node_id));
        let mut sum = vec![0.0; first.sum.len()];
        let mut span_count = 0;
        let mut distinct_source_count = 0;
        for child in sorted {
            if child.model_id != first.model_id || child.generation != first.generation
                || child.sum.len() != sum.len() { return Err(ContainerCentroidError::IncompatibleSpace); }
            for (target, value) in sum.iter_mut().zip(&child.sum) { *target += *value; }
            span_count += child.span_count;
            distinct_source_count += child.distinct_source_count;
        }
        Ok(Some(ContainerCentroid { node_id: node_id.into(), model_id: first.model_id.clone(),
            generation: first.generation, sum, span_count, distinct_source_count }))
    }
}
