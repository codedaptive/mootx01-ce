// codechi:test zit
//! Transferred fact fields the receiver checks: evidence offsets, schema and package.

use crate::derivations::{DerivationIdentity, DerivationOutcome, DerivationResult, DerivationSourceSnapshot, SourceRevision};
use std::collections::BTreeMap;
use super::fields::fact_evidence;
use crate::derivations::{DerivationCoverage, WorkKey};

#[test]
fn evidence_offsets_schema_and_package_are_checked() {
    let text = "é Ada lives in Paris.";
    let quote = "Ada lives in Paris";
    let start = text.find(quote).unwrap();
    let revision = SourceRevision::new("estate", "source", DerivationIdentity::content_digest(text), "content-kind:0");
    let source = DerivationSourceSnapshot::new(revision.clone(), text, true, true);
    let result = DerivationResult::new(WorkKey::new(revision, "fact-extraction", "recipe", "catalog", "policy"),
        "local", "model@1", "recipe", "profile", DerivationOutcome::CompleteWithResults,
        DerivationCoverage::new(vec![], BTreeMap::new(), vec![], true, None), vec![], 0).unwrap();
    let fact = serde_json::json!({"filedAt": 0.0, "sourceDrawerID": "source", "sourceDigest": DerivationIdentity::content_digest(text),
        "evidenceQuote": quote, "evidenceStartUTF8Byte": start, "evidenceEndUTF8Byte": start + quote.len(),
        "evidenceStart": 2, "evidenceEnd": 2 + quote.chars().count(),
        "extractionSchemaVersion": "v1", "extractorModelID": "model", "extractorModelVersion": "1"});
    assert!(fact_evidence(&fact, &source, &result));
    for (field, hostile) in [("evidenceStart", serde_json::json!(0)), ("evidenceEnd", serde_json::json!(99)),
        ("extractionSchemaVersion", serde_json::json!("")), ("extractorModelID", serde_json::json!("other")),
        ("extractorModelVersion", serde_json::json!("2"))] {
        let mut altered = fact.clone();
        altered[field] = hostile;
        assert!(!fact_evidence(&altered, &source, &result), "{field}");
    }
}
