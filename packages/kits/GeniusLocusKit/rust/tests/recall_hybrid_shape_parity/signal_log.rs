// The signal log a Hybrid Raw recall writes (developer builds only).

#[cfg(feature = "developer")]
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring};

#[cfg(feature = "developer")]
use super::four_drawer_estate;
#[cfg(feature = "developer")]
use super::support::{request, NOW};

/// Twin of Swift `hybridRawLogsEveryRowUnderTheRawFormula`: Hybrid Raw goes
/// through the Ranker like every scored recall; with a signal log configured
/// every candidate is logged under the `raw` formula with its final rank and
/// the entering lane's score as final.
#[cfg(feature = "developer")]
#[test]
fn hybrid_raw_logs_every_row_under_the_raw_formula() {
    let (coord, h, ids, query, oracle) = four_drawer_estate();
    // Held for the whole test: the log goes on pass and on panic.
    let scratch = crate::scratch::ScratchDir::new("signal-log-hybrid-raw");
    let path = scratch.join("signal-log.jsonl");
    coord.configure_signal_log(&h, Some(path.to_string_lossy().into_owned()), None);
    let result = coord
        .recall_scored(&h, request(GLKRecallMode::Hybrid, GLKRecallScoring::Raw, 10, Some(&query)), NOW + 10)
        .expect("hybrid raw recall");
    let got: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    assert_eq!(got, vec![ids[0].as_str(), ids[1].as_str(), ids[2].as_str()]);
    let text = std::fs::read_to_string(&path).expect("log written");
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with("{\"kind\":")).collect();
    assert_eq!(lines.len(), 3, "the three candidates the lanes listed are logged");
    let mut ranks: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    for line in &lines {
        let object: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("bad line {line}: {e}"));
        assert_eq!(object["formula"], "raw");
        let id = object["id"].as_str().unwrap().to_string();
        let entering = oracle.bm25.get(&id).or_else(|| oracle.vector.get(&id)).copied().unwrap_or(0.0) as f64;
        assert!((object["final"].as_f64().unwrap() - entering).abs() < 1e-6, "{id}: the logged final is the entering lane's score");
        ranks.insert(id, object["selectedRank"].as_u64().unwrap_or(0));
    }
    assert!(ranks[&ids[0]] == 1 && ranks[&ids[1]] == 2 && ranks[&ids[2]] == 3, "final ranks follow the merge order");
}

/// Twin of Swift `aRequestNamingADoorLogsToTheDoorPrefixedFile`.
#[cfg(feature = "developer")]
#[test]
fn a_request_naming_a_door_logs_to_the_door_prefixed_file() {
    let (coord, h, _ids, query, _oracle) = four_drawer_estate();
    // Held for the whole test: the logs go on pass and on panic.
    let dir = crate::scratch::ScratchDir::new("signal-log-door");
    let path = dir.join("signal-log-run1.jsonl");
    coord.configure_signal_log(&h, Some(path.to_string_lossy().into_owned()), None);
    for door in [None, Some("memory_search"), Some("recall_precise")] {
        let mut named = request(GLKRecallMode::Hybrid, GLKRecallScoring::Raw, 10, Some(&query));
        named.door = door.map(str::to_string);
        coord.recall_scored(&h, named, NOW + 10).expect("hybrid raw recall");
    }
    let door_path = dir.join("recall_precise-signal-log-run1.jsonl");
    let headers = |p: &std::path::Path| -> usize {
        std::fs::read_to_string(p).expect("log written").lines().filter(|l| l.starts_with("{\"kind\":")).count()
    };
    assert_eq!(headers(&path), 2, "the no-door and memory_search recalls write the configured file");
    assert_eq!(headers(&door_path), 1, "the recall_precise recall writes its own file");
}

/// Twin of Swift `aLoggedRowCarriesEveryFormulasScoreAndRank`.
#[cfg(feature = "developer")]
#[test]
fn a_logged_row_carries_every_formulas_score_and_rank() {
    use genius_locus_kit::recall_ranker::RecallFormula;
    let (coord, h, ids, query, _oracle) = four_drawer_estate();
    // Held for the whole test: the log goes on pass and on panic.
    let scratch = crate::scratch::ScratchDir::new("signal-log-every-formula");
    let path = scratch.join("signal-log.jsonl");
    coord.configure_signal_log(&h, Some(path.to_string_lossy().into_owned()), None);
    let result = coord
        .recall_scored(&h, request(GLKRecallMode::Hybrid, GLKRecallScoring::Raw, 10, Some(&query)), NOW + 10)
        .expect("hybrid raw recall");
    let got: Vec<&str> = result.hits.iter().map(|hit| hit.id.as_str()).collect();
    assert_eq!(got, vec![ids[0].as_str(), ids[1].as_str(), ids[2].as_str()]);
    let text = std::fs::read_to_string(&path).expect("log written");
    let mut lines = text.lines();
    let header: serde_json::Value = serde_json::from_str(lines.next().expect("header")).expect("header json");
    let names: Vec<&str> = RecallFormula::ALL.iter().map(|f| f.as_str()).collect();
    assert_eq!(header["formulas"], serde_json::json!(names));
    for line in lines {
        let object: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("bad line {line}: {e}"));
        let scores = object["formulaScores"].as_object().expect("formulaScores");
        let ranks = object["formulaRanks"].as_object().expect("formulaRanks");
        assert_eq!(scores.len(), names.len());
        assert_eq!(ranks.len(), names.len());
        let selected = object["selectedRank"].as_u64().unwrap_or(0);
        if selected > 0 {
            assert_eq!(ranks["raw"].as_u64(), Some(selected), "{}: the raw formula's rank is the returned rank", object["id"]);
        }
        assert!((scores["raw"].as_f64().unwrap() - object["final"].as_f64().unwrap()).abs() < 1e-6,
                "the raw formula's logged score is the row's final under the raw formula");
    }
}
