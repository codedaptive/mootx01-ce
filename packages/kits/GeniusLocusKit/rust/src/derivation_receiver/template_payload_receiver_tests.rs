// codechi:test rit
//! Template payload storage and ineligible-source snapshots on the receiver.

use crate::derivations::{DerivationIdentity, DerivationOutcome, DerivationResult, DerivationSourceSnapshot, SourceRevision};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use persistence_kit::{StorageRow, TypedValue};
use std::collections::BTreeMap;
use super::snapshot::snapshot;
use fact_extraction_kit::{FactTemplateLibrary, FactTemplatePayload, template_canonical};
use crate::derivations::{DerivationCoverage, WorkKey};

/// The receiver compares a stored LocusKit value with the artifact's value
/// converted as the publisher stores it; a template payload's bit
/// (ADR-037) must survive that conversion and the stored bytes, or every
/// synced template fact waits forever.
#[test]
fn stored_template_payload_round_trips_the_bit() {
    let library = FactTemplateLibrary::new(vec![serde_json::from_str(r#"{"schema_version":2,"template":"occupation","parent":"Routine Activities","shape":"factoid","bit":9,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["role","employer"],"qualifier":["employer"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"works_at","object":"qualifier"},{"predicate":"has_role","object":"value"}]}}"#).unwrap()], "lib".into()).unwrap();
    for bit in [Some(9), None] {
        let value = template_canonical(FactTemplatePayload { template: "occupation".into(), variant: None,
            parent: "Routine Activities".into(), fields: [("subject".to_string(), "Jane".to_string()),
            ("qualifier".to_string(), "Acme".to_string())].into(), conversation_date: None, speaker: None,
            source_row_id: "source#0".into(), library_digest: "lib".into(), bit,
            confidence: None, finder_confidence: None }, &library).unwrap();
        let stored = crate::derivations::FactDerivationAdapter::stored_canonical_value(&value,
            locus_kit::kg_fact_operational::KGAssertionKind::Asserted).unwrap();
        assert_eq!(stored.template_payload.as_ref().unwrap().bit, bit);
        // The stored bytes read back to the same value.
        let bytes = FactCanonicalValueStore::encoded_payload(&stored).unwrap();
        assert_eq!(FactCanonicalValueStore::decode_payload(&bytes).as_ref(), Some(&stored), "{bit:?}");
    }
}

fn ineligible_snapshot(task: &str) -> DerivationSourceSnapshot {
    let revision = SourceRevision::new("estate", "source", DerivationIdentity::content_digest("source text"), "content-kind:0");
    let result = DerivationResult::new(WorkKey::new(revision, task, "recipe", "catalog", "policy"),
        "local", "model@1", "recipe", "profile", DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec![], BTreeMap::new(), vec![], true, None), vec![], 0).unwrap();
    let row = BTreeMap::from([
        ("content".into(), TypedValue::Text("source text".into())),
        ("udcCode".into(), TypedValue::Text("004".into())),
        ("parent_node_id".into(), TypedValue::Text("parent".into())),
        ("adjectiveBitmap".into(), TypedValue::Bitmap(32)),
        ("operationalBitmap".into(), TypedValue::Bitmap(0)),
        ("tombstonedAt".into(), TypedValue::Null),
    ]);
    snapshot(&result, "source", &StorageRow::new(row)).expect("complete source row")
}

#[test]
fn ineligible_lattice_snapshot_is_authorized() {
    let snapshot = ineligible_snapshot(LatticeSuggestionAdapter::TASK_ID);
    assert!(!snapshot.eligible);
    assert!(snapshot.authorized, "lattice has no authorization step");
}

#[test]
fn ineligible_fact_snapshot_is_unauthorized() {
    let snapshot = ineligible_snapshot("fact-extraction");
    assert!(!snapshot.eligible);
    assert!(!snapshot.authorized);
}
