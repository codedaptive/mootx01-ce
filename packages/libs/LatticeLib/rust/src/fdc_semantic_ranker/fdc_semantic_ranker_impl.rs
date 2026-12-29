// fdc_semantic_ranker/fdc_semantic_ranker_impl.rs — FdcSemanticRanker's artifact load, rank and
// hierarchy decision.
//
// FILE SIZE: over 150 lines because it is one impl block (S-535).

use super::aggregate::aggregate;
use super::child_on_path::child_on_path;
use super::expected_model_size::expected_model_size;
use super::features::features;
use super::main_class::main_class;
use super::ratio_at_least::ratio_at_least;
use super::sha256_hex::sha256_hex;
use super::{
    BinaryCursor, FdcSemanticCandidate, FdcSemanticDecision, FdcSemanticMetadata, FdcSemanticRanker,
    FEATURE_SCHEMA, MAGIC, MINIMUM_MATCHED_FEATURES,
};
use crate::fdc_frame::FdcFrame;

impl FdcSemanticRanker {
    pub fn from_artifacts(metadata_json: &[u8], model: &[u8]) -> Option<Self> {
        let metadata: FdcSemanticMetadata = serde_json::from_slice(metadata_json).ok()?;
        if metadata.feature_schema != FEATURE_SCHEMA
            || metadata.feature_count == 0
            || metadata.feature_count > 1_048_576
            || !metadata.feature_count.is_power_of_two()
            || metadata.code_count != metadata.codes.len()
            || metadata.code_count != metadata.norms.len()
            || metadata.code_count > u16::MAX as usize
            || metadata.entry_count == 0
            || metadata.entry_count > u32::MAX as usize
            || metadata.norms.iter().any(|norm| *norm <= 0)
            || expected_model_size(metadata.feature_count, metadata.entry_count)
                != Some(model.len())
            || sha256_hex(model) != metadata.model_sha256
        {
            return None;
        }

        let mut cursor = BinaryCursor::new(model);
        if cursor.read_bytes(MAGIC.len())? != MAGIC {
            return None;
        }
        let feature_count = cursor.read_u32()? as usize;
        let code_count = cursor.read_u32()? as usize;
        let entry_count = cursor.read_u32()? as usize;
        if feature_count != metadata.feature_count
            || code_count != metadata.code_count
            || entry_count != metadata.entry_count
        {
            return None;
        }

        let mut offsets = Vec::with_capacity(feature_count + 1);
        for _ in 0..=feature_count {
            offsets.push(cursor.read_u32()?);
        }
        if offsets.first().copied() != Some(0)
            || offsets.last().copied() != Some(entry_count as u32)
            || offsets.windows(2).any(|pair| pair[0] > pair[1])
        {
            return None;
        }

        let mut code_indices = Vec::with_capacity(entry_count);
        for _ in 0..entry_count {
            let value = cursor.read_u16()?;
            if value as usize >= code_count {
                return None;
            }
            code_indices.push(value);
        }
        let weights = cursor.read_bytes(entry_count)?.to_vec();
        if weights.contains(&0) || !cursor.is_at_end() {
            return None;
        }

        Some(Self {
            metadata,
            offsets,
            code_indices,
            weights,
        })
    }

    pub fn rank(&self, text: &str, limit: usize) -> Vec<FdcSemanticCandidate> {
        if limit == 0 {
            return Vec::new();
        }
        let features = features(text, self.metadata.feature_count);
        if features.is_empty() {
            return Vec::new();
        }

        let mut scores = vec![0i64; self.metadata.code_count];
        let mut matched = vec![0usize; self.metadata.code_count];
        for feature in features {
            let start = self.offsets[feature] as usize;
            let end = self.offsets[feature + 1] as usize;
            for index in start..end {
                let code_index = self.code_indices[index] as usize;
                scores[code_index] += self.weights[index] as i64;
                matched[code_index] += 1;
            }
        }

        let mut candidates = Vec::with_capacity(self.metadata.code_count);
        for index in 0..self.metadata.code_count {
            if scores[index] <= 0 {
                continue;
            }
            candidates.push(FdcSemanticCandidate {
                code: self.metadata.codes[index].clone(),
                score: scores[index] * 1_000_000 / self.metadata.norms[index],
                matched_features: matched[index],
            });
        }
        candidates.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.matched_features.cmp(&a.matched_features))
                .then_with(|| a.code.cmp(&b.code))
        });
        candidates.truncate(limit);
        candidates
    }

    pub fn hierarchy_decision(&self, text: &str, frame: &FdcFrame) -> Option<FdcSemanticDecision> {
        let candidates = self.rank(text, self.metadata.code_count);
        self.hierarchy_decision_from_candidates(&candidates, frame)
    }

    pub(crate) fn hierarchy_decision_from_candidates(
        &self,
        candidates: &[FdcSemanticCandidate],
        frame: &FdcFrame,
    ) -> Option<FdcSemanticDecision> {
        let top = candidates.first()?;
        if top.matched_features < MINIMUM_MATCHED_FEATURES {
            return None;
        }

        let top_main = main_class(&top.code, frame);
        let second_score = candidates.get(1).map(|item| item.score).unwrap_or(0);
        let dominant_top = ratio_at_least(top.score, second_score, 3, 2);
        let main_buckets = aggregate(candidates, |candidate| {
            Some(main_class(&candidate.code, frame))
        });
        let aggregate_winner = main_buckets.first()?;
        let aggregate_runner_score = main_buckets.get(1).map(|item| item.score).unwrap_or(0);

        let (selected_main, selected_score, selected_runner_score) = if dominant_top {
            (top_main, top.score, second_score)
        } else {
            if !ratio_at_least(aggregate_winner.score, aggregate_runner_score, 6, 5) {
                return None;
            }
            (
                aggregate_winner.key.clone(),
                aggregate_winner.score,
                aggregate_runner_score,
            )
        };

        let selected_candidates: Vec<FdcSemanticCandidate> = candidates
            .iter()
            .filter(|candidate| main_class(&candidate.code, frame) == selected_main)
            .cloned()
            .collect();
        let selected_top = selected_candidates.first().unwrap_or(top);
        let mut selected_code = selected_main.clone();
        let child_buckets = aggregate(&selected_candidates, |candidate| {
            child_on_path(&candidate.code, &selected_main, frame)
        });
        if let Some(child_winner) = child_buckets.first().filter(|item| item.count >= 2) {
            let child_runner_score = child_buckets.get(1).map(|item| item.score).unwrap_or(0);
            let ordinary_dominance = ratio_at_least(child_winner.score, child_runner_score, 4, 3);
            let strong_dominance = ratio_at_least(child_winner.score, child_runner_score, 8, 5);
            let leading_children: Vec<String> = selected_candidates
                .iter()
                .take(2)
                .filter_map(|candidate| child_on_path(&candidate.code, &selected_main, frame))
                .collect();
            let leading_consensus = leading_children.len() == 2
                && leading_children
                    .iter()
                    .all(|child| child == &child_winner.key);
            if ordinary_dominance && (leading_consensus || strong_dominance) {
                selected_code = child_winner.key.clone();
            }
        }

        Some(FdcSemanticDecision {
            code: selected_code,
            main_class: selected_main,
            score: selected_score,
            runner_up_score: selected_runner_score,
            matched_features: selected_top.matched_features,
        })
    }
}
