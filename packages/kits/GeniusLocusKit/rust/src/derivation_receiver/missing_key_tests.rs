// codechi:test rit
//! Every missing required fact key is refused.

use std::collections::{BTreeMap, BTreeSet};
use super::fields::missing_required_fact_key;
use super::received_kg_facts::received_kg_facts;
use super::duplicate_key_tests::valid;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../Tests/Fixtures/adr032033/P14-missing-key-artifacts.json")).unwrap()
}
fn read(artifact_id: &str, text: &str) -> Result<Vec<locus_kit::kg_fact::KGFact>, String> {
    received_kg_facts(&BTreeMap::from([(artifact_id.to_string(), text.as_bytes().to_vec())])).map(|(facts, _)| facts)
}

#[test]
fn every_missing_required_key_is_refused() {
    let f = fixture();
    for (artifact_id, base) in f["bases"].as_object().unwrap() {
        let facts = read(artifact_id, base.as_str().unwrap()).unwrap();
        assert_eq!((facts.len(), facts[0].subject.as_str()), (1, "Ada"), "{artifact_id}");
    }
    assert!(valid(f["bases"]["facts-v1"].as_str().unwrap().as_bytes()));
    let refused = f["refused"].as_array().unwrap();
    assert_eq!(refused.len(), 12);
    let mut keys = BTreeSet::new();
    for case in refused {
        let (name, artifact_id, key, text) = (case["name"].as_str().unwrap(), case["artifactID"].as_str().unwrap(),
            case["missingKey"].as_str().unwrap(), case["text"].as_str().unwrap());
        keys.insert(key);
        assert_eq!(read(artifact_id, text), Err(format!("received fact missing required key {key}")), "{name}");
        let value: serde_json::Value = serde_json::from_str(text).unwrap();
        let fact = if artifact_id == "facts-v1" { &value[0] } else { &value["facts"][0] };
        assert!(fact.get(key).is_none(), "{name}");
        assert_eq!(missing_required_fact_key(fact), Some(key), "{name}");
        if artifact_id == "facts-v1" { assert!(!valid(text.as_bytes()), "{name}"); }
    }
    assert_eq!(keys, BTreeSet::from(["id", "subject", "predicate", "object", "sourceDrawerID", "filedAt"]));
}
