// codechi:test rit
//! The stored `kg_fact_canonical_values.canonical_payload` format, pinned by the
//! shared vector `../Tests/Conformance/canonical_payload_v1.json`. Both ports
//! encode every case to the vector's exact bytes, decode them, and agree on the
//! `rejected` and `accepted` tables.
use std::collections::{BTreeMap, BTreeSet};

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use serde::Deserialize;

use crate::scratch::ScratchDir;

#[derive(Deserialize)]
struct Vector { format: String, cases: Vec<Case>, rejected: Vec<Rejected>, accepted: Vec<Accepted>,
    #[serde(rename = "acceptedEarlier")] accepted_earlier: Vec<AcceptedEarlier> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AcceptedEarlier { name: String, payload: String, converts_to: String }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case { name: String, payload: String, legacy_rust: String }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rejected { name: String, payload: String, payload_hex: Option<String> }

impl Rejected {
    /// Byte-level rows (a byte-order mark, UTF-16, a raw NUL, invalid UTF-8) come as hex.
    fn bytes(&self) -> Vec<u8> {
        match &self.payload_hex {
            Some(hex) => (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect(),
            None => self.payload.as_bytes().to_vec(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Accepted { name: String, payload: String, decodes_as: String }

fn vector() -> Vector {
    serde_json::from_str(include_str!("../../Tests/Conformance/canonical_payload_v1.json")).expect("shared canonical payload vector")
}

fn decoded(name: &str, payload: &str) -> KGFactCanonicalValue {
    FactCanonicalValueStore::decode_payload(payload.as_bytes()).unwrap_or_else(|| panic!("{name} did not decode"))
}

#[test]
fn every_case_encodes_to_the_vector_bytes_and_decodes() {
    let vector = vector();
    assert_eq!(vector.format, "kg-fact-canonical-payload-v1");
    assert_eq!(vector.cases.len(), 12);
    for case in &vector.cases {
        let encoded = FactCanonicalValueStore::encoded_payload(&decoded(&case.name, &case.payload)).expect("encodes");
        assert_eq!(String::from_utf8(encoded).unwrap(), case.payload, "{}", case.name);
    }
}

#[test]
fn the_vector_covers_every_assertion_kind_value_type_and_precision() {
    let values: Vec<KGFactCanonicalValue> = vector().cases.iter().map(|c| decoded(&c.name, &c.payload)).collect();
    assert_eq!(values.iter().map(|v| v.assertion_kind.raw_value()).collect::<BTreeSet<_>>(), BTreeSet::from([0, 1, 2, 3]));
    assert_eq!(values.iter().map(|v| v.value_type.as_str()).collect::<BTreeSet<_>>(), BTreeSet::from(["date", "text"]));
    assert_eq!(values.iter().filter_map(|v| v.temporal_precision.as_deref()).collect::<BTreeSet<_>>(),
        BTreeSet::from(["day", "minute", "second", "monthDay", "month", "year"]));
    assert!(values.iter().any(|v| v.template_payload.is_some()));
    assert!(values.iter().any(|v| v.source_attribution_proof.is_some()));
}

/// Every case's earlier Rust encoding is not a shared-format value, and
/// converts to exactly the case's value.
#[test]
fn every_legacy_rust_case_converts_to_the_case_value() {
    for case in &vector().cases {
        assert_eq!(FactCanonicalValueStore::decode_payload(case.legacy_rust.as_bytes()), None, "{}", case.name);
        assert_eq!(FactCanonicalValueStore::earlier_rust_payload_value(case.legacy_rust.as_bytes()),
            Some(decoded(&case.name, &case.payload)), "{}", case.name);
    }
    assert_eq!(LocusKitError::unconverted_canonical_payload(), LocusKitError::CanonicalPayloadNeedsUpgrade(
        "a canonical fact value is stored in the retired Rust payload format; run `mootx01 upgrade` to convert it".into()));
}

/// Neither a value nor a convertible earlier-encoding row.
#[test]
fn rejected_payloads_are_neither_format() {
    let table = vector().rejected;
    assert!(table.len() >= 81);
    // Every row is checked, and every failing row is named.
    let accepted: Vec<&str> = table.iter().filter(|row| {
        let bytes = row.bytes();
        FactCanonicalValueStore::decode_payload(&bytes).is_some() || FactCanonicalValueStore::earlier_rust_payload_value(&bytes).is_some()
    }).map(|row| row.name.as_str()).collect();
    assert!(accepted.is_empty(), "rejected rows decoded: {accepted:?}");
    assert_eq!(FactCanonicalValueStore::decode_payload(b"not json"), None);
}

/// Variant bytes that decode to a case's value; re-encoding gives the case's bytes.
#[test]
fn accepted_payloads_decode_to_the_named_case() {
    let vector = vector();
    for row in &vector.accepted {
        let case = vector.cases.iter().find(|c| c.name == row.decodes_as).expect("named case");
        let value = decoded(&row.name, &row.payload);
        assert_eq!(value, decoded(&case.name, &case.payload), "{}", row.name);
        assert_eq!(String::from_utf8(FactCanonicalValueStore::encoded_payload(&value).unwrap()).unwrap(), case.payload, "{}", row.name);
    }
}

/// Earlier-encoding variants that convert to a case's value (a decoy key the
/// earlier decoder never binds changes nothing).
#[test]
fn accepted_earlier_payloads_convert_to_the_named_case() {
    let vector = vector();
    assert!(vector.accepted_earlier.len() >= 2);
    for row in &vector.accepted_earlier {
        let case = vector.cases.iter().find(|c| c.name == row.converts_to).expect("named case");
        assert_eq!(FactCanonicalValueStore::earlier_rust_payload_value(row.payload.as_bytes()),
            Some(decoded(&case.name, &case.payload)), "{}", row.name);
    }
}

/// The store writes the vector bytes and reads them back. A convertible
/// earlier-encoding row with matching columns is the upgrade error; a
/// rejected row, or a convertible one whose columns disagree, is skipped.
#[test]
fn the_store_writes_the_vector_bytes_and_refuses_only_convertible_legacy_rows() {
    let scratch = ScratchDir::new("canonical-payload");
    let path = scratch.file("canonical_payload.db");
    let store = SqliteDrawerStore::from_path(&path, 1_700_000_000, None, 5.0).expect("sqlite store");
    let storage = store.storage().expect("storage");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical schema");
    let rows = storage.row_store();
    let vector = vector();
    let mut expected = BTreeMap::new();
    for case in &vector.cases {
        let value = decoded(&case.name, &case.payload);
        FactCanonicalValueStore::insert(rows.as_ref(), &case.name, &value).expect("insert");
        expected.insert(case.name.clone(), value);
    }
    let by_id = |id: &str| StoragePredicate::Eq(Column::new("kg_fact_canonical_values", "fact_id"), TypedValue::Text(id.into()));
    for case in &vector.cases {
        let found = rows.query("kg_fact_canonical_values", Some(&by_id(&case.name)), &[], Some(1), None).expect("query");
        let stored = match found[0].get("canonical_payload") {
            Some(TypedValue::Json(bytes) | TypedValue::Blob(bytes)) => bytes.clone(),
            other => panic!("{}: {other:?}", case.name),
        };
        assert_eq!(String::from_utf8(stored).unwrap(), case.payload, "{}", case.name);
    }
    let ids: Vec<String> = expected.keys().cloned().collect();
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &ids).expect("values"), expected);

    let set = |id: &str, payload: &str, normalized: Option<&str>| {
        let mut values = BTreeMap::from([("canonical_payload".to_string(), TypedValue::Json(payload.as_bytes().to_vec()))]);
        if let Some(n) = normalized { values.insert("normalized_value".into(), TypedValue::Text(n.into())); }
        rows.update("kg_fact_canonical_values", values, &by_id(id)).expect("update");
    };
    let (first, second) = (&vector.cases[0], &vector.cases[1]);
    // Rejected bytes are skipped: the read succeeds without those rows.
    set(&first.name, &vector.rejected[0].payload, None);
    let unknown = vector.rejected.iter().find(|r| r.name == "earlier-unknown-assertion").expect("row");
    set(&second.name, &unknown.payload, None);
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &[first.name.clone(), second.name.clone()]), Ok(BTreeMap::new()));
    // A convertible row whose columns disagree with it is skipped too.
    set(&first.name, &first.legacy_rust, Some("something else"));
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &[first.name.clone()]), Ok(BTreeMap::new()));
    // Columns are compared by bytes: an NFD payload under an NFC column is
    // skipped, shared-format or earlier-format alike.
    set(&first.name, &first.payload.replace("\"acme\"", "\"cafe\u{301}\""), Some("caf\u{e9}"));
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &[first.name.clone()]), Ok(BTreeMap::new()));
    set(&first.name, &first.legacy_rust.replace("\"acme\"", "\"cafe\u{301}\""), Some("caf\u{e9}"));
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &[first.name.clone()]), Ok(BTreeMap::new()));
    // A temporal precision column that disagrees is skipped too.
    let dated = &vector.cases[2];
    rows.update("kg_fact_canonical_values", BTreeMap::from([("temporal_precision".to_string(), TypedValue::Text("year".into()))]),
        &by_id(&dated.name)).expect("update");
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &[dated.name.clone()]), Ok(BTreeMap::new()));
    set(&dated.name, &dated.legacy_rust, None);
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &[dated.name.clone()]), Ok(BTreeMap::new()));
    // A convertible row with matching columns is the upgrade error.
    set(&first.name, &first.legacy_rust, Some("acme"));
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &[first.name.clone()]),
        Err(LocusKitError::unconverted_canonical_payload()));
}

/// A template payload confidence outside [0, 1] is neither written nor read:
/// `encoded_payload` refuses it, and a stored row carrying one, with matching
/// columns, is skipped by `values`. Both ends of the range are kept.
#[test]
fn out_of_range_confidences_are_neither_written_nor_read() {
    let scratch = ScratchDir::new("canonical-bounds");
    let vector = vector();
    let case = vector.cases.iter().find(|c| c.name == "template-confidences").expect("case");
    let value = decoded(&case.name, &case.payload);
    let with = |confidence: Option<f64>, finder: Option<f64>| {
        let mut changed = value.clone();
        let payload = changed.template_payload.as_mut().expect("template payload");
        payload.confidence = confidence;
        payload.finder_confidence = finder;
        changed
    };
    for (confidence, finder) in [(1.0000000000000002, 0.5), (-0.25, 0.5), (1e308, 0.5), (0.5, 1.5), (0.5, -1e-05),
                                 (f64::NAN, 0.5), (0.5, f64::INFINITY)] {
        assert!(FactCanonicalValueStore::encoded_payload(&with(Some(confidence), Some(finder))).is_err(),
            "{confidence} {finder}");
    }
    for (confidence, finder) in [(Some(0.0), Some(1.0)), (Some(1.0), Some(0.0)), (None, None), (None, Some(0.25))] {
        let bounded = with(confidence, finder);
        let bytes = FactCanonicalValueStore::encoded_payload(&bounded).expect("in range encodes");
        assert_eq!(FactCanonicalValueStore::decode_payload(&bytes), Some(bounded));
    }

    let path = scratch.file("canonical_bounds.db");
    let store = SqliteDrawerStore::from_path(&path, 1_700_000_000, None, 5.0).expect("sqlite store");
    let storage = store.storage().expect("storage");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical schema");
    let rows = storage.row_store();
    FactCanonicalValueStore::insert(rows.as_ref(), &case.name, &value).expect("insert");
    let ids = [case.name.clone()];
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &ids), Ok(BTreeMap::from([(case.name.clone(), value.clone())])));
    let above = vector.rejected.iter().find(|r| r.name == "confidence-above-one").expect("row");
    rows.update("kg_fact_canonical_values",
        BTreeMap::from([("canonical_payload".to_string(), TypedValue::Json(above.payload.as_bytes().to_vec()))]),
        &StoragePredicate::Eq(Column::new("kg_fact_canonical_values", "fact_id"), TypedValue::Text(case.name.clone())))
        .expect("update");
    assert_eq!(FactCanonicalValueStore::values(rows.as_ref(), &ids), Ok(BTreeMap::new()));
}
