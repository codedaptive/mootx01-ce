// 3: under the log, every technique ranks as it does when its own formula is
// selected. The signal log exists only with the `developer` feature, so the
// root declares this module under it.

use std::collections::HashMap;

use genius_locus_kit::recall::GLKRecallScoring;
use genius_locus_kit::recall_ranker::RecallFormula;
use locus_kit::filter::HydrationLevel;

use super::four_drawer;
use super::support::{request, NOW};

#[cfg(feature = "developer")]
#[test]
fn every_technique_ranks_as_its_own_call() {
    let fixture = four_drawer();
    let probe = fixture.coord.recall_scored(&fixture.handle,
        request(&fixture, GLKRecallScoring::Raw, HydrationLevel::Structured, RecallFormula::Raw, "memory_search"), NOW + 1000).expect("probe");
    let rated = probe.hits.last().expect("a hit").id.clone();
    fixture.coord.estate_for(&fixture.handle).expect("estate").upsert_recall_ratings(&[locus_kit::recall_rating::RecallRating {
        drawer_id: rated, rating: 5.0, contests: 1, updated_at: "2023-11-14T22:13:20Z".into(),
    }]).expect("rating");
    let ranks = |formula: RecallFormula| -> HashMap<String, serde_json::Value> {
        let scratch = crate::scratch::ScratchDir::new(&format!("eq-technique-{}", formula.as_str()));
        let path = scratch.file("log.jsonl");
        fixture.coord.configure_signal_log(&fixture.handle, Some(path.clone()), Some("eq".into()));
        fixture.coord.recall_scored(&fixture.handle,
            request(&fixture, GLKRecallScoring::Raw, HydrationLevel::Structured, formula, "memory_search"), NOW + 1000).expect("recall");
        fixture.coord.configure_signal_log(&fixture.handle, None, None);
        let mut by_id = HashMap::new();
        for line in std::fs::read_to_string(&path).expect("log").lines().filter(|l| !l.starts_with("{\"kind\":")) {
            let object: serde_json::Value = serde_json::from_str(line).expect("line");
            by_id.insert(object["id"].as_str().unwrap().to_string(), object["formulaRanks"].clone());
        }
        by_id
    };
    let under_raw = ranks(RecallFormula::Raw);
    for formula in RecallFormula::ALL {
        let own = ranks(formula);
        for (id, r) in &own {
            assert_eq!(under_raw[id][formula.as_str()], r[formula.as_str()], "{} ranks {id} as its own call does", formula.as_str());
        }
    }
}
