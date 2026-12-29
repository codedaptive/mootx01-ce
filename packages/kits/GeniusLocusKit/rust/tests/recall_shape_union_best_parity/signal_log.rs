// The recall signal log on the union-best lane (developer builds only).

#[cfg(feature = "developer")]
use std::collections::HashMap;

#[cfg(feature = "developer")]
use genius_locus_kit::recall::RecallShape;

#[cfg(feature = "developer")]
use super::support::{union_best_matrix, NOW};
#[cfg(feature = "developer")]
use super::two_provider_estate;

/// The recall signal log: with a path configured, a union-best matrix-aware
/// recall appends one JSON line per scored candidate, the indexed drawers
/// among them with their selected rank and per-provider dense cosines; with
/// no path configured nothing is written. Twin of Swift
/// `logsEveryScoredCandidate`.
#[cfg(feature = "developer")]
#[test]
fn signal_log_writes_one_line_per_scored_candidate() {
    let (coord, h, ids) = two_provider_estate();
    // Held for the whole test: the log goes on pass and on panic.
    let scratch = crate::scratch::ScratchDir::new("signal-log");
    let path = scratch.join("signal-log.jsonl");
    let path_str = path.to_string_lossy().into_owned();
    let query = "timeout retry policy";

    coord.recall_scored(&h, union_best_matrix(query, None), NOW + 5).expect("recall");
    assert!(!path.exists(), "nothing is written before a path is configured");

    coord.configure_signal_log(&h, Some(path_str.clone()), None);
    let result = coord.recall_scored(&h, union_best_matrix(query, None), NOW + 5).expect("recall");
    assert!(result.hits.iter().any(|hit| ids.contains(&hit.id)));
    let text = std::fs::read_to_string(&path).expect("log written");
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with("{\"kind\":")).collect();
    assert!(!lines.is_empty());
    let mut saw_indexed = false;
    for line in &lines {
        let object: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("bad line {line}: {e}"));
        for key in ["query", "id", "selectedRank", "formula", "final", "raw", "locus", "bm25", "vector", "dense",
                    "span", "cross", "fieldFit", "coOccurrence", "temporal", "graph", "preference",
                    "sources", "ranks", "denseSignals"] {
            assert!(object.get(key).is_some(), "line lacks {key}: {line}");
        }
        assert_eq!(object["query"], query);
        assert_eq!(object["formula"], "weighted", "matrixAware with no Shape formula ranks by `weighted`");
        assert!(object["cross"].is_null(), "no directive, formula or stage scored the cross column: null, never 0");
        assert!(!object["ranks"].as_object().unwrap().is_empty(), "every logged row was listed by at least one lane");
        if ids.iter().any(|id| object["id"] == id.as_str()) {
            saw_indexed = true;
            assert!(object["selectedRank"].as_u64().unwrap_or(0) >= 1, "a returned drawer carries its rank");
            assert!(!object["denseSignals"].as_object().unwrap().is_empty(), "an indexed drawer carries its per-provider dense cosine");
        }
    }
    assert!(saw_indexed, "the indexed drawers are among the logged candidates");

    coord.configure_signal_log(&h, None, None);
    coord.recall_scored(&h, union_best_matrix(query, None), NOW + 5).expect("recall");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "clearing the path stops the log");
}

/// A Shape naming `rrf` on the union-best lane fuses every lane the rows
/// carry a rank for: every logged row some lane ranked scores above 0 under
/// the `rrf` formula (an empty lane list would score every row 0 and leave
/// the order to the selector). Twin of Swift `rrfFormulaFusesEveryRankedLane`.
#[cfg(feature = "developer")]
#[test]
fn rrf_formula_on_union_best_fuses_every_ranked_lane() {
    let (coord, h, ids) = two_provider_estate();
    // Held for the whole test: the log goes on pass and on panic.
    let scratch = crate::scratch::ScratchDir::new("signal-log-rrf");
    let path = scratch.join("signal-log.jsonl");
    let path_str = path.to_string_lossy().into_owned();
    coord.configure_signal_log(&h, Some(path_str.clone()), None);
    let shape = RecallShape::new(HashMap::new(), None).with_formula("rrf");
    let result = coord.recall_scored(&h, union_best_matrix("timeout retry policy", Some(shape)), NOW + 5).expect("recall");
    assert!(result.hits.iter().any(|hit| ids.contains(&hit.id)));
    let text = std::fs::read_to_string(&path).expect("log written");
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with("{\"kind\":")).collect();
    assert!(!lines.is_empty());
    for line in &lines {
        let object: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("bad line {line}: {e}"));
        assert_eq!(object["formula"], "rrf", "the Shape's formula is the one the Ranker applied");
        assert!(!object["ranks"].as_object().unwrap().is_empty(), "every logged row was listed by at least one lane");
        assert!(object["final"].as_f64().unwrap_or(0.0) > 0.0, "a ranked row scores under rrf: {line}");
    }
}
