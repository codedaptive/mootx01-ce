// header: the query header line of a scored recall's log.

use std::collections::HashMap;

use super::json_text::{num, str_json};
use super::LANE_WEIGHT_KEYS;

/// The query header line (see the module comment for the schema).
#[allow(clippy::too_many_arguments)]
pub(crate) fn header(query: &str, run_id: Option<&str>, formula: &str, scoring: &str, pool: usize,
                     dense_factor: f32, parameters: &HashMap<String, f32>,
                     budget: Option<&crate::recall_signal_budget::RecallSignalBudget>,
                     lane_weight: &dyn Fn(&str) -> f32, formulas: &[&str]) -> String {
    let mut keys: Vec<&String> = parameters.keys().collect();
    keys.sort();
    let params = keys.iter().map(|k| format!("{}:{}", str_json(k), num(parameters[*k]))).collect::<Vec<_>>().join(",");
    let budget_text = match budget {
        Some(b) => format!(
            "{{\"locus\":{},\"bm25\":{},\"vector\":{},\"span\":{},\"cross\":{},\"fieldFit\":{},\"matrix\":{},\"graph\":{},\"preference\":{},\"agreement\":{}}}",
            num(b.locus), num(b.bm25), num(b.vector), num(b.span), num(b.cross), num(b.field_fit), num(b.matrix),
            num(b.graph), num(b.preference), num(b.agreement)),
        None => "null".to_string(),
    };
    let weights = LANE_WEIGHT_KEYS.iter().map(|k| format!("{}:{}", str_json(k), num(lane_weight(k)))).collect::<Vec<_>>().join(",");
    let formula_list = formulas.iter().map(|f| str_json(f)).collect::<Vec<_>>().join(",");
    format!("{{\"kind\":\"query\",\"runId\":{},\"query\":{},\"formula\":{},\"scoring\":{},\"pool\":{},\"denseFactor\":{},\"parameters\":{{{}}},\"budget\":{},\"laneWeights\":{{{}}},\"formulas\":[{}]}}",
            run_id.map(str_json).unwrap_or_else(|| "null".to_string()), str_json(query), str_json(formula),
            str_json(scoring), pool, num(dense_factor), params, budget_text, weights, formula_list)
}
