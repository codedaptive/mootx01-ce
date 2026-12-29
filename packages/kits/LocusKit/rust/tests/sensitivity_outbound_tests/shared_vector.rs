// codechi:test rit
//! The shared-vector readers: `outbound` and `retractionIDs` from `sensitivity_ceiling_v1.json`.

use std::collections::BTreeMap;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use locus_kit::sensitivity_filtered_storage::SensitivityRetractionError;
use persistence_kit::*;
use serde_json::Value;
use uuid::Uuid;

use super::support::*;

// MARK: - Shared-vector readers

fn tier(raw: &Value) -> AdjectiveSensitivity {
    let raw = raw.as_i64().expect("ceiling");
    assert!(matches!(raw, 0 | 16 | 32 | 48), "a ceiling is a tier");
    AdjectiveSensitivity::from_raw(raw)
}

#[test]
fn every_outbound_case_passes_suppresses_or_tombstones_as_the_shared_list_says() {
    let vector = vector();
    let tables = tables(&vector);
    assert_eq!(tables.len(), 6, "the six ceiling-scoped tables");
    let cases = vector["outbound"].as_array().expect("outbound cases");
    assert_eq!(cases.len(), 37, "the shared list's outbound cases");
    let f = fixture(None);
    for case in cases {
        let name = case["name"].as_str().expect("name");
        let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), tier(&case["ceiling"]), crate::support::fixed_clock::fixed_clock());
        let event = match case["event"].as_str().expect("event") {
            "insert" => StorageEvent::Insert,
            "update" => StorageEvent::Update,
            "delete" => StorageEvent::Delete,
            other => panic!("{name}: unknown event {other}"),
        };
        let valuesless = case["valuesless"].as_bool().expect("valuesless");
        for table in &tables {
            let label = format!("{name} / {table}");
            let key = Uuid::new_v4();
            if valuesless {
                match &case["held"] {
                    Value::String(none) if none == "none" => {}
                    held => store(&f.inner, table, key, held.as_i64()),
                }
            }
            let sent = change(table, event, key, (!valuesless).then(|| row(key, case["sent"].as_i64())));
            let feed = f.observer.feed(table);
            feed.send(sent.clone()).expect("seed the upstream");
            drop(feed);
            let output = ceiling.observer().observe(table, every_event()).expect("observe");
            let received = drain(&output, &label);
            match case["expect"].as_str().expect("expect") {
                "pass" => {
                    assert_eq!(received.len(), 1, "{label}: one change passes");
                    assert_unchanged(&received[0], &sent, &label);
                }
                "suppress" => assert!(received.is_empty(), "{label}: nothing reaches the output: {received:?}"),
                "tombstone" => {
                    assert_eq!(received.len(), 1, "{label}: exactly one tombstone: {received:?}");
                    assert_tombstone(&received[0], table, key, &label);
                }
                other => panic!("{label}: unknown expectation {other}"),
            }
        }
    }
}

#[test]
fn every_retraction_id_case_names_the_key_the_shared_list_says() {
    let vector = vector();
    let cases = vector["retractionIDs"].as_array().expect("retractionIDs cases");
    assert_eq!(cases.len(), 6, "the shared list's retraction id cases");
    for case in cases {
        let name = case["name"].as_str().expect("name");
        let mut values = BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(RESTRICTED))]);
        match case["idType"].as_str().expect("idType") {
            "text" | "empty" => { values.insert("id".to_string(), TypedValue::Text(case["id"].as_str().expect("id").to_string())); }
            "uuid" => { values.insert("id".to_string(), TypedValue::Uuid(Uuid::parse_str(case["id"].as_str().expect("id")).expect("uuid"))); }
            "absent" => {}
            other => panic!("{name}: unknown idType {other}"),
        }
        let rows: Arc<dyn RowStore> = Arc::new(HeldRows { table: "drawers".into(), rows: vec![StorageRow::new(values)] });
        let f = fixture(Some(rows));
        let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
        let _upstream = f.observer.feed("drawers");
        let output = ceiling.observer().observe("drawers", events(&[StorageEvent::Delete])).expect("observe");
        let result = ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]);
        assert_eq!(ceiling.sync_ceiling(), AdjectiveSensitivity::Elevated, "{name}: the ceiling is lowered");
        match case["expect"].as_str().expect("expect") {
            "missingRowIdentifier" => {
                assert_eq!(result, Err(SensitivityRetractionError::MissingRowIdentifier { table: "drawers".into() }), "{name}: refused");
            }
            key => {
                assert_eq!(result, Ok(()), "{name}: retracted");
                let key = Uuid::parse_str(key).expect("expected key");
                assert_tombstone(&next(&output, name), "drawers", key, name);
            }
        }
        quiet(&output, &format!("{name}: no further tombstone"));
    }
}
