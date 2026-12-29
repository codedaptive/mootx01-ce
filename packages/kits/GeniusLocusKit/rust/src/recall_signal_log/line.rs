// line: one pool-slot row line of a scored recall's log.

use std::collections::HashMap;

use super::json_text::{num, str_json};

/// One line (see the module comment for the schema). A NaN span or cross
/// prints as `null` (not scored); `ranks` keys print in `LANE_RANK_KEYS`
/// order.
#[allow(clippy::too_many_arguments)]
pub(crate) fn line(query: &str, id: &str, selected_rank: usize, formula: &str, final_score: f32, raw: f32,
                   locus: f32, bm25: f32, vector: f32, dense: f32, span: f32, cross: f32,
                   field_fit: f32, co_occurrence: f32, temporal: f32, graph: f32, preference: f32,
                   source_mask: u16, ranks: &HashMap<String, usize>, dense_signals: &HashMap<String, f32>,
                   magnitudes: &[(&str, f32)],
                   formula_scores: &[(&str, f32)], formula_ranks: &[(&str, usize)]) -> String {
    let opt = |v: f32| if v.is_nan() { "null".to_string() } else { num(v) };
    let magnitude_text = if magnitudes.is_empty() { "null".to_string() } else {
        format!("{{{}}}", magnitudes.iter().map(|(k, v)| format!("{}:{}", str_json(k), num(*v))).collect::<Vec<_>>().join(","))
    };
    let mut keys: Vec<&String> = dense_signals.keys().collect();
    keys.sort();
    let signals = keys.iter().map(|k| format!("{}:{}", str_json(k), num(dense_signals[*k]))).collect::<Vec<_>>().join(",");
    let rank_text = crate::recall_ranker::LANE_RANK_KEYS.iter()
        .filter_map(|lane| ranks.get(*lane).filter(|r| **r > 0).map(|r| format!("{}:{}", str_json(lane), r)))
        .collect::<Vec<_>>().join(",");
    format!("{{\"query\":{},\"id\":{},\"selectedRank\":{},\"formula\":{},\"final\":{},\"raw\":{},\"locus\":{},\"bm25\":{},\"vector\":{},\"dense\":{},\"span\":{},\"cross\":{},\"fieldFit\":{},\"coOccurrence\":{},\"temporal\":{},\"graph\":{},\"preference\":{},\"sources\":{},\"ranks\":{{{}}},\"denseSignals\":{{{}}},\"magnitudes\":{},\"formulaScores\":{{{}}},\"formulaRanks\":{{{}}}}}",
        str_json(query), str_json(id), selected_rank, str_json(formula), num(final_score), num(raw), num(locus), num(bm25), num(vector), num(dense),
        opt(span), opt(cross), num(field_fit), num(co_occurrence), num(temporal), num(graph), num(preference), source_mask, rank_text, signals, magnitude_text,
        formula_scores.iter().map(|(f, v)| format!("{}:{}", str_json(f), num(*v))).collect::<Vec<_>>().join(","),
        formula_ranks.iter().map(|(f, r)| format!("{}:{}", str_json(f), r)).collect::<Vec<_>>().join(","))
}
