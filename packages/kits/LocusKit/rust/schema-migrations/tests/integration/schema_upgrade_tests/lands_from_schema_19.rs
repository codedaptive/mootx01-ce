// codechi:test rit

use locus_kit_schema_migrations::{upgrade_path, SchemaUpgradePath};
use locus_kit::schema::SCHEMA_VERSION;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;

use super::support::*;

#[test]
fn schema_19_populated_estate_lands_at_current_preserving_data_and_repairing_event_time() {
    let db = TempDb::new();
    let drawer_id = "d-v19-1";
    let fact_id   = "f-v19-1";

    {
        let storage = open(&db.path);
        storage.open(&schema_19()).expect("stamp schema 19");
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 19);

        let mut drawer: BTreeMap<String, TypedValue> = BTreeMap::new();
        drawer.insert("id".into(), TypedValue::Text(drawer_id.into()));
        drawer.insert("content".into(), TypedValue::Text("v19 drawer".into()));
        drawer.insert("parent_node_id".into(), TypedValue::Text("n1".into()));
        drawer.insert("addedBy".into(), TypedValue::Text("test".into()));
        drawer.insert("filedAt".into(), TypedValue::Text("2024-01-01T00:00:00Z".into()));
        drawer.insert("embeddingModelID".into(), TypedValue::Text("t1".into()));
        drawer.insert("provenance".into(), TypedValue::Int(0));
        drawer.insert("adjectiveBitmap".into(), TypedValue::Int(0));
        drawer.insert("operationalBitmap".into(), TypedValue::Int(0));
        drawer.insert("lineageID".into(), TypedValue::Text(String::new()));
        drawer.insert("udcCode".into(), TypedValue::Text(String::new()));
        storage.row_store().insert("drawers", drawer).expect("insert drawer");

        let mut fact: BTreeMap<String, TypedValue> = BTreeMap::new();
        fact.insert("id".into(), TypedValue::Text(fact_id.into()));
        fact.insert("subject".into(), TypedValue::Text("sky".into()));
        fact.insert("predicate".into(), TypedValue::Text("is".into()));
        fact.insert("object".into(), TypedValue::Text("blue".into()));
        fact.insert("sourceDrawerID".into(), TypedValue::Text(drawer_id.into()));
        fact.insert("adjectiveBitmap".into(), TypedValue::Int(0));
        fact.insert("operationalBitmap".into(), TypedValue::Int(0));
        fact.insert("provenanceBitmap".into(), TypedValue::Int(0));
        fact.insert("filedAt".into(), TypedValue::Text("2024-01-01T00:00:00Z".into()));
        fact.insert("addedBy".into(), TypedValue::Text(String::new()));
        fact.insert("foreignSourceKey".into(), TypedValue::Text(String::new()));
        fact.insert("foreignRecordID".into(), TypedValue::Text(String::new()));
        storage.row_store().insert("kg_facts", fact).expect("insert kg_fact");

        assert_eq!(
            storage.row_store().query("drawers", None, &[], None, None).unwrap().len(), 1,
            "drawer count before hop"
        );
        assert_eq!(
            storage.row_store().query("kg_facts", None, &[], None, None).unwrap().len(), 1,
            "fact count before hop"
        );
        storage.close().unwrap();
    }

    assert_eq!(upgrade_path(19), SchemaUpgradePath::Upgrade { from: 19 });

    let storage = open(&db.path);
    crate::support::upgrade(storage.as_ref());

    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 25);

    let repaired = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    let drawer_row = repaired.first().expect("the v19 drawer");
    assert_eq!(drawer_row.get("eventTime"), drawer_row.get("filedAt"), "{drawer_row:?}");
    let mut refused: BTreeMap<String, TypedValue> = BTreeMap::new();
    refused.insert("id".into(), TypedValue::Text("d-null-event-time".into()));
    refused.insert("content".into(), TypedValue::Text("refused".into()));
    refused.insert("parent_node_id".into(), TypedValue::Text("n1".into()));
    refused.insert("addedBy".into(), TypedValue::Text("test".into()));
    refused.insert("filedAt".into(), TypedValue::Text("2024-01-01T00:00:00Z".into()));
    refused.insert("embeddingModelID".into(), TypedValue::Text("t1".into()));
    refused.insert("provenance".into(), TypedValue::Int(0));
    refused.insert("adjectiveBitmap".into(), TypedValue::Int(0));
    refused.insert("operationalBitmap".into(), TypedValue::Int(0));
    refused.insert("lineageID".into(), TypedValue::Text(String::new()));
    refused.insert("udcCode".into(), TypedValue::Text(String::new()));
    assert!(storage.row_store().insert("drawers", refused).is_err(), "a row without an event time is refused");

    let all_drawers = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    let all_facts   = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
    assert_eq!(all_drawers.len(), 1, "drawer count after hop");
    assert_eq!(all_facts.len(),   1, "fact count after hop");

    let row = &all_facts[0];
    assert_eq!(row.get("id"), Some(&TypedValue::Text(fact_id.into())), "id preserved after hop");
    assert_eq!(row.get("evidenceQuote"),           Some(&TypedValue::Text(String::new())), "evidenceQuote default");
    assert_eq!(row.get("sourceDigest"),            Some(&TypedValue::Text(String::new())), "sourceDigest default");
    assert_eq!(row.get("extractorProviderID"),     Some(&TypedValue::Text(String::new())), "extractorProviderID default");
    assert_eq!(row.get("extractorModelID"),        Some(&TypedValue::Text(String::new())), "extractorModelID default");
    assert_eq!(row.get("extractorModelVersion"),   Some(&TypedValue::Text(String::new())), "extractorModelVersion default");
    assert_eq!(row.get("extractionSchemaVersion"), Some(&TypedValue::Text(String::new())), "extractionSchemaVersion default");
    assert_eq!(row.get("searchProjection"),        Some(&TypedValue::Text(String::new())), "searchProjection default");
    assert_eq!(row.get("searchProjectionVersion"), Some(&TypedValue::Text(String::new())), "searchProjectionVersion default");
    assert_eq!(row.get("evidenceStart"),       Some(&TypedValue::Int(-1)), "evidenceStart default");
    assert_eq!(row.get("evidenceEnd"),         Some(&TypedValue::Int(-1)), "evidenceEnd default");
    assert_eq!(row.get("evidenceStartUTF8Byte"), Some(&TypedValue::Int(-1)), "evidenceStartUTF8Byte default");
    assert_eq!(row.get("evidenceEndUTF8Byte"), Some(&TypedValue::Int(-1)), "evidenceEndUTF8Byte default");

    assert!(
        columns_exist(&storage, "fact_extractor_models", &["recipe_id", "is_active"]),
        "fact_extractor_models must exist after hop"
    );
    assert_eq!(
        storage.row_store().query("fact_extractor_models", None, &[], None, None).unwrap().len(),
        0,
        "fact_extractor_models must be empty"
    );

    assert_eq!(row.get("predicate"), Some(&TypedValue::Text("is".into())), "predicate preserved after hop");

    storage.close().unwrap();
}
