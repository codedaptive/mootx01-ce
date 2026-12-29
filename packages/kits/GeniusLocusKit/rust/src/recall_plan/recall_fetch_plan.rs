// RecallFetchPlan: the plan of one union-best recall, its techniques and their needs.

use std::collections::{BTreeMap, HashMap};

use locus_kit::filter::HydrationLevel;

use crate::recall::GLKRecallScoring;
use crate::recall_ranker::{parameters, RecallFormula};

use super::{
    by_door_formula, door_index, BodyRows, CrossScope, PlanInputs, RecallFetchKey, RecallNeeds, RecallSignal,
    RecallTechnique, GRAPH_EXPANSION_TOTAL_CAP, RECALL_FORMULA_BY_DOOR_META_KEY,
};

/// The plan of one union-best recall.
#[derive(Debug, Clone)]
pub struct RecallFetchPlan {
    pub techniques: Vec<RecallTechnique>,
    pub selected: usize,
    pub needs: RecallNeeds,
    pub frontier_k: usize,
    pub fetch_key: RecallFetchKey,
    /// `recall_formula_by_door` when the door's nibble was reserved.
    pub degraded_stages: Vec<String>,
}

impl RecallFetchPlan {
    /// The technique whose order is returned.
    pub fn selected_technique(&self) -> &RecallTechnique { &self.techniques[self.selected] }

    /// Plan one union-best recall: the Shape's formula, else the door's
    /// nibble when non-zero, else the manifest's, else the scoring default;
    /// one technique in normal mode, every formula under the developer log.
    pub fn make(inputs: &PlanInputs) -> RecallFetchPlan {
        let mut degraded = Vec::new();
        let mut door_formula = None;
        if inputs.shape_formula.is_none() {
            if let (Some(word), Some(door)) = (inputs.by_door, inputs.door.as_deref().and_then(door_index)) {
                match by_door_formula(word, door) {
                    Ok(f) => door_formula = f,
                    Err(_) => degraded.push(RECALL_FORMULA_BY_DOOR_META_KEY.to_string()),
                }
            }
        }
        let formula = inputs.shape_formula.or(door_formula).or(inputs.manifest_formula)
            .unwrap_or_else(|| RecallFormula::union_best_default(inputs.scoring));
        let (techniques, selected) = if inputs.developer_log {
            (RecallFormula::ALL.iter().map(|&f| Self::technique(f, inputs)).collect::<Vec<_>>(),
             RecallFormula::ALL.iter().position(|f| *f == formula).unwrap_or(0))
        } else {
            (vec![Self::technique(formula, inputs)], 0)
        };
        let needs = techniques.iter().fold(RecallNeeds::default(), |acc, t| acc.union(&t.needs));
        RecallFetchPlan {
            techniques, selected, needs, frontier_k: inputs.frontier_k,
            fetch_key: inputs.fetch_key.clone(), degraded_stages: degraded,
        }
    }

    /// One technique: the formula under its parameters, its cells, and its
    /// proposal membership.
    pub fn technique(formula: RecallFormula, inputs: &PlanInputs) -> RecallTechnique {
        let params = parameters(formula, &inputs.manifest_parameters, &inputs.shape_parameters);
        let needs = Self::cells(formula, &params, inputs);
        let mut propose_from: BTreeMap<String, usize> = BTreeMap::new();
        for signal in &needs.propose {
            if let (Some(lane), Some(depth)) = (signal.lane_rank_key(), needs.depth.get(signal)) {
                let entry = propose_from.entry(lane.to_string()).or_insert(0);
                *entry = (*entry).max(*depth);
            }
        }
        RecallTechnique { formula, parameters: params, propose_from: Some(propose_from), needs }
    }

    /// The needs table of `formula` under `params`.
    pub fn cells(formula: RecallFormula, params: &HashMap<String, f32>, inputs: &PlanInputs) -> RecallNeeds {
        use RecallSignal::*;
        let has_query_intent = inputs.corpus_present && (inputs.has_query_text || inputs.query_engram_present);
        let k = inputs.frontier_k;
        let mut needs = RecallNeeds::default();
        needs.propose.insert(Graph);
        needs.depth.insert(Graph, GRAPH_EXPANSION_TOTAL_CAP);
        if !has_query_intent { needs.propose.insert(Locus); needs.depth.insert(Locus, k); }
        if inputs.corpus_present && inputs.has_query_text {
            needs.propose.insert(Bm25); needs.depth.insert(Bm25, inputs.lexical_depth);
            needs.propose.insert(Dense); needs.depth.insert(Dense, k);
        }
        if inputs.query_engram_present && inputs.vector_store_present && inputs.corpus_present {
            needs.propose.insert(Hamming); needs.depth.insert(Hamming, k);
        }
        if inputs.query_fingerprint_present && inputs.vector_store_present {
            needs.propose.insert(Fingerprint); needs.depth.insert(Fingerprint, k);
        }
        needs.cross_scope = if inputs.developer_log { CrossScope::WholePool }
            else if inputs.rerank_apply || formula.reads_cross(params) { CrossScope::BudgetSlice }
            else { CrossScope::Off };
        for s in [Bm25, Hamming, Dense, Matrix, GraphScore, Preference, Bodies] { needs.fill.insert(s); }
        if has_query_intent && inputs.scope_named { needs.fill.insert(Locus); }
        if inputs.span_available && inputs.has_query_text
            && (inputs.developer_log || formula.reads_span(params)
                || inputs.scoring == GLKRecallScoring::MatrixAware || needs.cross_scope != CrossScope::Off)
        {
            needs.fill.insert(Span);
        }
        if formula == RecallFormula::Weighted || inputs.developer_log { needs.fill.insert(Ratings); }
        if needs.cross_scope != CrossScope::Off { needs.fill.insert(Cross); }
        let mut bodies = BodyRows::TIE_ROWS;
        if needs.cross_scope != CrossScope::Off { bodies = bodies.union(BodyRows::CROSS_ROWS); }
        if inputs.hydration == HydrationLevel::Full { bodies = bodies.union(BodyRows::MMR_ROWS); }
        if inputs.hydration != HydrationLevel::BitmapOnly { bodies = bodies.union(BodyRows::RETURNED_ROWS); }
        needs.bodies = bodies;
        needs.log = inputs.developer_log;
        needs
    }
}
