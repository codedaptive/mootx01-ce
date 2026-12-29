// codechi:test rit
//! Fact artifacts' `filedAt` through the Rust receiver, from both ports.
//! Over 150 lines: the tests of the fact artifacts' `filedAt` through the receiver; the conversion splits a test file only past 300 lines.

use super::*;
use crate::derivations::{DerivationIdentity, DerivationOutcome, DerivationResult, DerivationSourceSnapshot, SourceRevision};
use persistence_kit::{Storage, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use super::fields::{eq, fact_evidence};
use super::received_kg_facts::received_kg_facts;
use super::validate_artifact::validate_artifact;
use crate::derivations::{DerivationArtifactRef, DerivationCoverage, FactDerivationAdapter, SourceByteRange, WorkKey};
use locus_kit::drawer_store::DrawerStore as _;

pub(super) fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../Tests/Fixtures/adr032033/P14-fact-artifact-filed-at.json")).unwrap()
}
pub(super) fn result(f: &serde_json::Value, artifact: &[u8]) -> DerivationResult {
    let text = f["sourceText"].as_str().unwrap();
    let revision = SourceRevision::new("estate", f["fact"]["sourceDrawerID"].as_str().unwrap(),
        DerivationIdentity::content_digest(text), "content-kind:0");
    let work = WorkKey::new(revision, FactDerivationAdapter::TASK_ID, FactDerivationAdapter::SEMANTIC_RECIPE_ID,
        FactDerivationAdapter::CATALOG_ID, FactDerivationAdapter::TARGET_POLICY_REVISION);
    let shape = FactDerivationAdapter::SHAPE_ID.to_string();
    let coverage = DerivationCoverage::new(vec![shape.clone()],
        BTreeMap::from([(shape, vec![SourceByteRange::new(0, text.len() as i64)])]), vec![], true, None);
    let reference = DerivationArtifactRef::new("facts-v1", "kg-facts.v1", 1,
        DerivationIdentity::raw_digest(artifact), artifact.len() as i64, 1);
    DerivationResult::new(work, "peer", "model@1", "recipe", "profile", DerivationOutcome::CompleteWithResults,
        coverage, vec![reference], 0).unwrap()
}
/// An estate store holding the fixture fact's row, filed at `filed_at`,
/// and its binding, both naming `result`.
pub(super) fn receiver(f: &serde_json::Value, result: &DerivationResult, filed_at: i64) -> Arc<dyn Storage> {
    let drawers = locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(1_800_000_000_000, None).unwrap();
    let storage = drawers.storage().unwrap();
    crate::hydration::open_estate_layout(storage.as_ref()).unwrap();
    let v = &f["fact"];
    let mut row = BTreeMap::new();
    for column in ["id","subject","predicate","object","sourceDrawerID","addedBy","foreignSourceKey","foreignRecordID",
        "evidenceQuote","sourceDigest","extractorProviderID","extractorModelID","extractorModelVersion",
        "extractionSchemaVersion","searchProjection","searchProjectionVersion"] {
        row.insert(column.to_string(), TypedValue::Text(v[column].as_str().unwrap().into()));
    }
    for column in ["evidenceStart","evidenceEnd","evidenceStartUTF8Byte","evidenceEndUTF8Byte",
        "adjectiveBitmap","operationalBitmap","provenanceBitmap"] {
        row.insert(column.to_string(), TypedValue::Int(v[column].as_i64().unwrap()));
    }
    row.insert("template_bitmap".into(), TypedValue::Int(0));
    row.insert("derivation_result_id".into(), TypedValue::Text(result.result_id.clone()));
    row.insert("filedAt".into(), TypedValue::Timestamp(filed_at));
    storage.row_store().upsert("kg_facts", row, &["id".to_string()]).unwrap();
    storage.row_store().upsert("fact_derivation_bindings", BTreeMap::from([
        ("id".to_string(), TypedValue::Text(v["id"].as_str().unwrap().into())),
        ("result_id".to_string(), TypedValue::Text(result.result_id.clone())),
        ("work_key_digest".to_string(), TypedValue::Text(result.work_key.digest().unwrap())),
        ("source_revision_digest".to_string(), TypedValue::Text(result.work_key.source_revision.digest().unwrap())),
        ("content_kind".to_string(), TypedValue::Int(0))]), &["id".to_string()]).unwrap();
    storage
}
fn accepts(f: &serde_json::Value, artifact: &[u8], filed_at: i64) -> bool {
    let result = result(f, artifact);
    let storage = receiver(f, &result, filed_at);
    received_fact_rows(&result, &BTreeMap::from([("facts-v1".to_string(), artifact.to_vec())]),
        storage.row_store().as_ref()).unwrap()
}

/// A stored fact row with no readable adjective never agrees with its
/// artifact.
#[test]
fn a_stored_row_with_no_readable_adjective_is_refused() {
    let f = fixture();
    let artifact = f["rustArtifact"].as_str().unwrap().as_bytes();
    let result = result(&f, artifact);
    let filed_at = f["filedAtMillis"].as_i64().unwrap();
    let storage = receiver(&f, &result, filed_at);
    let artifacts = BTreeMap::from([("facts-v1".to_string(), artifact.to_vec())]);
    assert!(received_fact_rows(&result, &artifacts, storage.row_store().as_ref()).unwrap(), "the fixture agrees");
    storage.row_store().update("kg_facts", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Null)]),
        &eq("kg_facts", "id", f["fact"]["id"].as_str().unwrap())).unwrap();
    assert!(!received_fact_rows(&result, &artifacts, storage.row_store().as_ref()).unwrap());
}

/// A received fact artifact that does not decode is an invalid row
/// (`ReceiveError::Invalid`), so the receiver
/// pass counts it and moves on; a decodable one goes through the row check.
#[test]
fn an_undecodable_received_fact_artifact_is_invalid() {
    let f = fixture();
    let artifact = f["rustArtifact"].as_str().unwrap().as_bytes();
    let result = result(&f, artifact);
    let storage = receiver(&f, &result, 0);
    for bytes in [b"{".to_vec(), b"[1".to_vec()] {
        for key in ["facts-v1", "canonical-facts-v1"] {
            let checked = received_fact_rows(&result, &BTreeMap::from([(key.to_string(), bytes.clone())]),
                storage.row_store().as_ref());
            assert!(matches!(checked, Err(ReceiveError::Invalid(_))), "{key}: {checked:?}");
        }
    }
}

#[test]
fn rust_decodes_its_own_artifacts_filed_at_to_the_staged_value() {
    let f = fixture();
    for case in [&f, &f["wholeSecond"]] {
        let artifacts = BTreeMap::from([("facts-v1".to_string(), case["rustArtifact"].as_str().unwrap().as_bytes().to_vec())]);
        let (facts, _) = received_kg_facts(&artifacts).unwrap();
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].filed_at, case["filedAtMillis"].as_i64().unwrap());
    }
}

#[test]
fn a_swift_and_a_rust_fact_result_are_accepted_by_the_rust_receiver() {
    let f = fixture();
    let text = f["sourceText"].as_str().unwrap();
    for (case, port) in [(&f, "swiftArtifact"), (&f, "rustArtifact"),
        (&f["wholeSecond"], "swiftArtifact"), (&f["wholeSecond"], "rustArtifact")] {
        let millis = case["filedAtMillis"].as_i64().unwrap();
        let artifact = case[port].as_str().unwrap().as_bytes();
        let artifacts = BTreeMap::from([("facts-v1".to_string(), artifact.to_vec())]);
        let (facts, _) = received_kg_facts(&artifacts).unwrap();
        assert_eq!(facts[0].filed_at, millis, "{port}");
        let result = result(&f, artifact);
        let source = DerivationSourceSnapshot::new(result.work_key.source_revision.clone(), text, true, true);
        let values: Vec<serde_json::Value> = serde_json::from_slice(artifact).unwrap();
        assert!(fact_evidence(&values[0], &source, &result), "{port}");
        assert!(accepts(&f, artifact, millis), "{port}");
    }
}

/// An absent bitmap key reads as 0, so the row check accepts a fact that omits
/// a zero bitmap; a stored row that differs from 0 is still refused.
#[test]
fn an_absent_bitmap_key_reads_as_zero() {
    let f = fixture();
    let millis = f["filedAtMillis"].as_i64().unwrap();
    let mut facts: Vec<serde_json::Value> = serde_json::from_str(f["swiftArtifact"].as_str().unwrap()).unwrap();
    for key in ["adjectiveBitmap", "provenanceBitmap", "operationalBitmap"] {
        assert_eq!(facts[0].as_object_mut().unwrap().remove(key), Some(serde_json::json!(0)), "{key}");
    }
    let artifact = serde_json::to_vec(&facts).unwrap();
    assert!(accepts(&f, &artifact, millis));
    let mut nonzero = facts.clone();
    nonzero[0]["adjectiveBitmap"] = 1.into();
    assert!(!accepts(&f, &serde_json::to_vec(&nonzero).unwrap(), millis));
}

#[test]
fn the_rust_receiver_refuses_a_mismatched_filed_at() {
    let f = fixture();
    let millis = f["filedAtMillis"].as_i64().unwrap();
    let artifact = f["swiftArtifact"].as_str().unwrap();
    // The row was filed one millisecond later than the artifact says.
    assert!(!accepts(&f, artifact.as_bytes(), millis + 1));
    // The artifact carries another date than the row.
    let wire = f["wireFiledAt"].as_f64().unwrap();
    let shifted = artifact.replace(&format!("\"filedAt\":{wire}"), &format!("\"filedAt\":{}", wire + 1.0));
    assert_ne!(shifted, artifact);
    assert!(!accepts(&f, shifted.as_bytes(), millis));
    // Milliseconds since 1970 in the artifact are refused.
    let legacy = artifact.replace(&format!("\"filedAt\":{wire}"), &format!("\"filedAt\":{millis}"));
    assert_ne!(legacy, artifact);
    assert!(!accepts(&f, legacy.as_bytes(), millis));
}

/// A fact whose `filedAt` is missing or not a number is invalid at
/// preparation, never a result left waiting.
#[test]
fn a_fact_without_a_numeric_filed_at_is_invalid() {
    let f = fixture();
    let text = f["sourceText"].as_str().unwrap();
    let artifact = f["swiftArtifact"].as_str().unwrap();
    let wire = f["wireFiledAt"].as_f64().unwrap();
    let valid = |bytes: &str| {
        let result = result(&f, bytes.as_bytes());
        let source = DerivationSourceSnapshot::new(result.work_key.source_revision.clone(), text, true, true);
        validate_artifact(&result, &BTreeMap::from([("facts-v1".to_string(), bytes.as_bytes().to_vec())]), &source, None)
    };
    assert!(valid(artifact));
    let field = format!("\"filedAt\":{wire},");
    assert!(artifact.contains(&field));
    let result = result(&f, artifact.as_bytes());
    let source = DerivationSourceSnapshot::new(result.work_key.source_revision.clone(), text, true, true);
    for hostile in [String::new(), "\"filedAt\":\"1\",".to_string(), "\"filedAt\":null,".to_string()] {
        let altered = artifact.replace(&field, &hostile);
        assert!(!valid(&altered), "{hostile}");
        // `fact_evidence` is the per-fact check of both artifact kinds
        // (`facts-v1` and every fact of `canonical-facts-v1`).
        let values: Vec<serde_json::Value> = serde_json::from_str(&altered).unwrap();
        assert!(!fact_evidence(&values[0], &source, &result), "{hostile}");
    }
}
