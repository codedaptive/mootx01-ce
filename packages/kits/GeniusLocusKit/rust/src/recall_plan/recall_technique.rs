// RecallTechnique: a formula under its resolved parameters and the lanes it proposes from.

use std::collections::{BTreeMap, HashMap};

use crate::recall_ranker::{parameters, RecallFormula};

use super::RecallNeeds;

/// One technique: a formula under its resolved parameters and the lanes it
/// proposes from (lane rank key → depth; `None` = every row belongs).
#[derive(Debug, Clone, PartialEq)]
pub struct RecallTechnique {
    pub formula: RecallFormula,
    pub parameters: HashMap<String, f32>,
    pub propose_from: Option<BTreeMap<String, usize>>,
    pub needs: RecallNeeds,
}

impl RecallTechnique {
    /// Whether slot `index` of `rows` is in this technique's proposal set:
    /// its rank in any proposing lane is in `1..=depth`.
    pub fn proposes(&self, index: usize, rows: &crate::recall_ranker::RecallRows) -> bool {
        let Some(propose_from) = &self.propose_from else { return true };
        propose_from.iter().any(|(lane, depth)| {
            rows.lane_rank.get(lane).is_some_and(|r| r[index] >= 1 && r[index] <= *depth)
        })
    }

    /// Every formula of the library with its own parameters and no proposal
    /// mask (the hybrid and corpus-only rows under the developer log).
    pub fn every_formula(manifest: &HashMap<String, f32>, shape: &HashMap<String, f32>) -> Vec<RecallTechnique> {
        RecallFormula::ALL.iter().map(|&formula| RecallTechnique {
            formula, parameters: parameters(formula, manifest, shape), propose_from: None,
            needs: RecallNeeds::default(),
        }).collect()
    }
}
