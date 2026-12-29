//! The shared duplicate-key fixture through the receive entry point, split by behaviour;
//! this file holds the shared cases and readers.

use crate::derivations::received_json;
use crate::derivations::{DerivationIdentity, DerivationResult, DerivationSourceSnapshot, DerivationStore};
use persistence_kit::TypedValue;
use std::collections::{BTreeMap, BTreeSet};
use super::fields::{eq, fact_string};
use super::received_canonical_facts::ReceivedCanonicalFacts;
use super::received_kg_facts::received_kg_facts;
use super::validate_artifact::validate_artifact;
use super::fact_artifact_filed_at_tests::{fixture as filed_at_fixture, receiver, result};
use crate::derivations::received_json::Document;

mod fixture_case_tests;
mod text_rule_tests;


struct Case { name: String, artifact_id: String, rule: String, bytes: Vec<u8> }

fn cases(kind: &str) -> Vec<Case> {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../../Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json")).unwrap();
    f[kind].as_array().unwrap().iter().map(|c| Case { name: c["name"].as_str().unwrap().to_owned(),
        artifact_id: c["artifactID"].as_str().unwrap().to_owned(), rule: c["rule"].as_str().unwrap().to_owned(),
        bytes: c["text"].as_str().unwrap().as_bytes().to_vec() }).collect()
}
/// The fixture's document for a case: an artifact ID, or `envelope`.
fn document(artifact_id: &str) -> Document {
    match artifact_id { "envelope" => Document::Envelope, "canonical-facts-v1" => Document::CanonicalFacts, _ => Document::Facts }
}
/// The receiver's read of a case's document: `received_kg_facts` for an
/// artifact (the count of facts), the entry point's envelope decode for an
/// envelope (the count of covered shapes).
fn receive(c: &Case) -> Result<usize, String> {
    if c.artifact_id == "envelope" {
        return received_json::from_slice::<DerivationResult>(&c.bytes)
            .map(|r| r.coverage.covered_ranges_by_shape.len()).map_err(|e| e.to_string());
    }
    let (facts, _) = received_kg_facts(&BTreeMap::from([(c.artifact_id.clone(), c.bytes.clone())]))?;
    assert_eq!(facts.first().map(|f| f.subject.as_str()), Some("Ada"), "{}", c.name);
    Ok(facts.len())
}
/// Whether the artifact check accepts `artifact` as the filed-at
/// fixture's `facts-v1` result (shared with `missing_key_tests`).
pub(super) fn valid(artifact: &[u8]) -> bool {
    let f = filed_at_fixture();
    let result = result(&f, artifact);
    let source = DerivationSourceSnapshot::new(result.work_key.source_revision.clone(), f["sourceText"].as_str().unwrap(), true, true);
    validate_artifact(&result, &BTreeMap::from([("facts-v1".to_string(), artifact.to_vec())]), &source, None)
}
