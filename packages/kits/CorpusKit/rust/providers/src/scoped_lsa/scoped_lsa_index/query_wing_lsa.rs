//! `ScopedLsaIndex::query_wing_lsa`.

use crate::lsa::LsaProvider;
use corpus_kit::content::content_digest_bytes;
use std::collections::{HashMap, HashSet};
use synapsekit::FloatMetric;

use super::super::{ScopedLsaDocument, ScopedLsaRead};
use super::ScopedLsaIndex;

impl ScopedLsaIndex {
    pub fn query_wing_lsa(&self, query: &str, wing_id: &str, limit: usize,
                          current_documents: &[ScopedLsaDocument],
                          allowed_ids: Option<&HashSet<String>>) -> Result<Option<ScopedLsaRead>, String> {
        let model_id = Self::model_id(wing_id)?;
        let generation = self.serving_generation(&model_id)?;
        if generation <= 0 { return Ok(None); }
        let key = Self::basis_key(&model_id, generation);
        let Some(row) = self.basis.load(&key, "1.1.0").map_err(|e| e.to_string())? else { return Ok(None); };
        let basis_digest = content_digest_bytes(&row.basis);
        let provider = LsaProvider::from_serialized_basis(&row.basis).map_err(|e| e.to_string())?;
        let probe = provider.embed_float(query).unwrap_or_default();
        let covered = self.coverage.covered_content_ids(&key, &basis_digest).map_err(|e| e.to_string())?;
        let references: HashMap<_, _> = self.counts.references(&key, "1.1.0")
            .map_err(|e| e.to_string())?.into_iter().map(|r| (r.content_id.clone(), r)).collect();
        let admitted: HashSet<_> = current_documents.iter().filter_map(|document| {
            let reference = references.get(&document.id)?;
            (covered.contains(&document.id)
                && allowed_ids.map_or(true, |ids| ids.contains(&document.id))
                && reference.revision == document.revision
                && reference.digest == document.digest).then(|| document.id.clone())
        }).collect();
        let matches = if probe.is_empty() { Vec::new() } else {
            self.vectors.find_nearest_float_accepting(&probe, &model_id, limit,
                FloatMetric::Cosine, &|id| admitted.contains(id)).map_err(|e| format!("{e:?}"))?
        };
        if self.serving_generation(&model_id)? != generation
            || matches.iter().any(|item| item.generation != generation) {
            return Err("scoped LSA generation mismatch".into());
        }
        Ok(Some(ScopedLsaRead {
            generation: basis_digest, model_id,
            dimensions: provider.effective_rank(), matches,
        }))
    }
}
