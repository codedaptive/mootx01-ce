//! `RoomTopicStore::build` and the owned build it settles.

use corpus_kit::basis_store::PersistedBasis;
use corpus_kit::content::content_digest_bytes;
use corpus_kit::tokenizer::default_keyword_tokens;
use crate::scoped_lsa::{owned_building_generation, settle_owned_shadow};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use substrate_ml::nmf::NMFAlternatingLeastSquares;
use synapsekit::{VectorKind, VectorPayload, VectorPayloadInput};

use super::topic_basis::{TopicBasis, TopicChest, TopicMember};
use super::{RoomTopicBuildOptions, RoomTopicBuildReport, RoomTopicDocument, RoomTopicStore};

impl RoomTopicStore {
    /// Builds the room's topic generation. Every exit that does not publish ends the
    /// building shadow of `nmf-v1/<room>` (SPEC B-30): the early returns before any
    /// shadow is begun, and a failure after one is begun or resumed. A shadow that a
    /// stopped build left open is resumed, not begun again, when this build publishes.
    pub fn build<F>(&self, room_id: &str, membership_revision: &str,
        cohort: &[RoomTopicDocument], options: &RoomTopicBuildOptions, now_millis: i64,
        still_current: F, should_cancel: &AtomicBool) -> Result<RoomTopicBuildReport, String>
    where F: FnMut() -> Result<bool, String> {
        let model = Self::model_id(room_id)?;
        let outcome = self.build_owned(model.clone(), room_id, membership_revision,
            cohort, options, now_millis, still_current, should_cancel);
        settle_owned_shadow(&self.vectors, &model, outcome, |report| report.completed)
    }

    /// The room build proper. It may return early without ending its shadow: `build`
    /// settles that, so no early return here can leak one.
    fn build_owned<F>(&self, model: String, room_id: &str, membership_revision: &str,
        cohort: &[RoomTopicDocument], options: &RoomTopicBuildOptions, now_millis: i64,
        mut still_current: F, should_cancel: &AtomicBool) -> Result<RoomTopicBuildReport, String>
    where F: FnMut() -> Result<bool, String> {
        // The Find step of CORPUSKIT_SPEC B-30: the first statement, before the
        // floor, budget and cancellation checks.
        let resumable = owned_building_generation(&self.vectors, &model)?;
        let old = self.load(&model, self.serving(&model)?)?.map(|(_, digest)| digest);
        let mut ordered = cohort.to_vec(); ordered.sort_by(|a, b| a.id.cmp(&b.id));
        if options.minimum_sources < 3 || options.rank == 0 || options.max_iterations == 0 ||
            options.max_cells == 0 || ordered.len() < options.minimum_sources ||
            ordered.len() > options.max_documents {
            return Ok(Self::refused(cohort.len(), &old, "work_budget_or_floor"));
        }
        let unique: HashSet<_> = ordered.iter().map(|r| &r.id).collect();
        if unique.len() != ordered.len() || ordered.iter().any(|r| r.raw_state < 0 || r.raw_state > 3 ||
            (r.raw_sensitivity != 0 && r.raw_sensitivity != 16) || r.chest_id.is_empty() || r.digest.is_empty()) {
            return Err("invalid room topic cohort".into());
        }
        let cancelled = |flag: &AtomicBool| flag.load(Ordering::Acquire);
        if cancelled(should_cancel) || !still_current()? {
            return Ok(Self::refused(ordered.len(), &old, "changed_or_cancelled"));
        }
        let counts: Vec<HashMap<String, usize>> = ordered.iter().map(|row| {
            let mut terms = HashMap::new();
            for token in default_keyword_tokens(&row.text) { *terms.entry(token).or_insert(0) += 1; }
            terms
        }).collect();
        let vocabulary: Vec<String> = counts.iter().flat_map(|r| r.keys().cloned())
            .collect::<BTreeSet<_>>().into_iter().collect();
        if vocabulary.is_empty() || vocabulary.len() > options.max_cells / ordered.len() {
            return Ok(Self::refused(ordered.len(), &old, "work_budget_or_empty"));
        }
        let matrix: Vec<Vec<f32>> = counts.iter().map(|terms| vocabulary.iter()
            .map(|term| *terms.get(term).unwrap_or(&0) as f32).collect()).collect();
        let rank = options.rank.min(ordered.len()).min(vocabulary.len());
        let fit = NMFAlternatingLeastSquares::factorize(&matrix, rank, options.max_iterations,
            1e-4, options.seed, room_id, now_millis as f64 / 1000.0);
        if !fit.final_error.is_finite() || cancelled(should_cancel) || !still_current()? {
            return Ok(Self::refused(ordered.len(), &old, "changed_or_cancelled"));
        }
        let mut grouped: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, row) in ordered.iter().enumerate() { grouped.entry(row.chest_id.clone()).or_default().push(i); }
        let chests: Vec<TopicChest> = grouped.into_iter().map(|(id, indexes)| {
            let vector = (0..rank).map(|k| indexes.iter().map(|&i| fit.w[i][k]).sum::<f32>() / indexes.len() as f32).collect();
            TopicChest { id, members: indexes.iter().map(|&i| ordered[i].id.clone()).collect(), vector }
        }).collect();
        let payload = TopicBasis { membership_revision: membership_revision.into(), vocabulary,
            terms_by_topic: fit.h.clone(), members: ordered.iter().map(|r| TopicMember {
                id: r.id.clone(), chest_id: r.chest_id.clone(), revision: r.revision,
                digest: r.digest.clone(), state: Some(r.raw_state), tier: Some(r.raw_sensitivity), }).collect(), chests };
        let blob = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
        let digest = content_digest_bytes(&blob);
        // Resume the shadow that a stopped build left at G, or begin a new one (SPEC B-30).
        let shadow = match resumable {
            Some(generation) => generation,
            None => {
                let allocated = self.vectors.begin_shadow_generation(&[&model]).map_err(|e| format!("{e:?}"))?;
                *allocated.get(&model).ok_or("shadow generation missing")?
            }
        };
        // A failure from here on returns through `?`, and the settle in build ends the shadow.
        (|| -> Result<(), String> {
            self.basis.upsert(&PersistedBasis { model_id: format!("{model}@{shadow}"),
                model_version: "1.1.0".into(), basis: blob, trained_at_secs: now_millis / 1000,
                trained_chunk_count: ordered.len() }).map_err(|e| format!("{e:?}"))?;
            let vectors: Vec<VectorPayloadInput> = payload.chests.iter().map(|chest| {
                let mut raw = VectorPayload::from_f32(&chest.vector);
                raw.kind = VectorKind::Container;
                VectorPayloadInput {
                item_id: chest.id.clone(), vector_index: 3, payload: raw,
                model_id: model.clone(), model_version: "1.1.0".into(), filed_at_ms: now_millis,
            }}).collect();
            let room_vector: Vec<f32> = (0..rank).map(|k|
                fit.w.iter().map(|row| row[k]).sum::<f32>() / ordered.len() as f32).collect();
            let mut raw = VectorPayload::from_f32(&room_vector);
            raw.kind = VectorKind::Container;
            let mut vectors = vectors;
            vectors.push(VectorPayloadInput { item_id: room_id.to_lowercase(), vector_index: 3,
                payload: raw, model_id: model.clone(), model_version: "1.1.0".into(),
                filed_at_ms: now_millis });
            self.vectors.replace_model_vectors(&model, &vectors).map_err(|e| format!("{e:?}"))?;
            Ok(())
        })()?;
        if cancelled(should_cancel) || !still_current()? {
            return Ok(Self::refused(ordered.len(), &old, "changed_or_cancelled"));
        }
        self.vectors.publish_shadow_generation(&[&model]).map_err(|e| format!("{e:?}"))?;
        Ok(RoomTopicBuildReport { requested: ordered.len(), covered: ordered.len(),
            old_generation: old, new_generation: Some(digest), completed: true, reason: None,
            rank, iterations: fit.iterations, reconstruction_error: fit.final_error })
    }
}
