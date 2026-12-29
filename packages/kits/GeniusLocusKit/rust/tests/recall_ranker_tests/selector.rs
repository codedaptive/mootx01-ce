// codechi:test rit
use std::collections::HashMap;

use genius_locus_kit::recall_ranker::{self, RecallFormula};

use super::support::{context, neutral, rows};

#[cfg(feature = "developer")]
#[test]
fn rank_applies_the_selector_numbers_the_rows_and_logs_every_row() {
    let rows = rows();
    let empty = HashMap::new();
    // Held for the whole test: the log goes on pass and on panic.
    let scratch = crate::scratch::ScratchDir::new("ranker");
    let path = scratch.join("ranker.jsonl");
    let path_str = path.to_string_lossy().into_owned();
    let ctx = context(RecallFormula::Lexical, &neutral, &empty, Some(path_str.clone()));
    let techniques = genius_locus_kit::recall_plan::RecallTechnique::every_formula(&HashMap::new(), &HashMap::new());
    let (scores, ranked) = recall_ranker::rank(&rows, &ctx, &techniques, |scores| {
        let mut idx: Vec<usize> = (0..scores.len()).collect();
        idx.sort_by(|a, b| scores[*b].partial_cmp(&scores[*a]).unwrap());
        idx.truncate(2);
        idx
    });
    assert_eq!(scores.len(), 4);
    assert_eq!(ranked.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a", "c"]);
    assert_eq!(ranked.iter().map(|r| r.rank).collect::<Vec<_>>(), [1, 2]);
    let text = std::fs::read_to_string(&path).expect("log written");
    let header: serde_json::Value = serde_json::from_str(text.lines().next().expect("header")).expect("header json");
    assert_eq!(header["kind"], "query", "the query header leads");
    assert_eq!(header["runId"], "run-7");
    assert_eq!(header["formula"], "lexical");
    assert_eq!(header["scoring"], "matrixAware");
    assert_eq!(header["pool"], 4);
    assert!(header["budget"].is_null(), "no budget on this path reads null");
    assert_eq!(header["laneWeights"]["bm25"], 1.0);
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with("{\"kind\":")).collect();
    assert_eq!(lines.len(), 4, "every row is logged, returned or not");
    let mut by_id: HashMap<String, serde_json::Value> = HashMap::new();
    for line in lines {
        let object: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("bad line {line}: {e}"));
        by_id.insert(object["id"].as_str().unwrap().to_string(), object);
    }
    assert_eq!(by_id["a"]["selectedRank"], 1);
    assert_eq!(by_id["b"]["selectedRank"], 0);
    assert_eq!(by_id["a"]["formula"], "lexical");
    assert!((by_id["c"]["final"].as_f64().unwrap() - 0.5).abs() < 1e-6, "final is the formula's score (lexical: bm25)");
    assert!((by_id["b"]["raw"].as_f64().unwrap() - 1.0).abs() < 1e-6, "raw is the row's lane-max relevance, not the formula's score");
    assert!(by_id["b"]["final"].as_f64().unwrap().abs() < 1e-6, "b has no bm25: lexical scores it 0 while raw stays 1");
    assert!(by_id["a"]["span"].is_null(), "a has no span row: null, not 0");
    assert!((by_id["b"]["span"].as_f64().unwrap() - 0.9).abs() < 1e-6);
    assert!(by_id["b"]["cross"].is_null());
    let ranks = by_id["c"]["ranks"].as_object().unwrap();
    assert_eq!(ranks["bm25"], 2);
    assert_eq!(ranks["hamming"], 2);
    assert_eq!(ranks["dense"], 2);
    assert_eq!(ranks["span"], 2);
}

/// Every technique ranks the rows in its proposal set; a row outside it ranks
/// 0 and keeps its score (RECALL-PLAN-01). Twin of Swift
/// `everyFormulaScoresMasksEachTechniquesRows`.
#[test]
fn every_formula_scores_masks_each_techniques_rows() {
    use genius_locus_kit::recall_plan::RecallTechnique;
    let rows = rows();
    let signals = HashMap::new();
    let ctx = context(RecallFormula::Lexical, &neutral, &signals, None);
    let unmasked = RecallTechnique {
        formula: RecallFormula::Lexical, parameters: HashMap::new(), propose_from: None, needs: Default::default(),
    };
    // The fixture ranks a, c and d in the bm25 lane and b and c in the
    // Hamming and dense lanes; a technique proposing from bm25 alone holds a,
    // c and d, and b is outside it.
    let bm25_only = RecallTechnique {
        propose_from: Some([("bm25".to_string(), 10)].into_iter().collect()), ..unmasked.clone()
    };
    let every = recall_ranker::every_formula_scores(&rows, &ctx, &[unmasked, bm25_only.clone()]);
    assert_eq!(every.len(), 2);
    assert_eq!(every[0].1, every[1].1, "the mask never changes a score");
    let members: Vec<usize> = (0..rows.count()).filter(|&i| bm25_only.proposes(i, &rows)).collect();
    assert_eq!(members.iter().map(|&i| rows.ids[i].as_str()).collect::<Vec<_>>(), vec!["a", "c", "d"]);
    assert_eq!(every[1].2[1], 0, "b is outside the bm25 set: rank 0");
    let mut member_ranks: Vec<usize> = members.iter().map(|&i| every[1].2[i]).collect();
    member_ranks.sort();
    assert_eq!(member_ranks, vec![1, 2, 3], "the set's rows rank 1…n among themselves");
    assert!(every[0].2.iter().all(|&r| r > 0), "no mask: every row ranks");
}
