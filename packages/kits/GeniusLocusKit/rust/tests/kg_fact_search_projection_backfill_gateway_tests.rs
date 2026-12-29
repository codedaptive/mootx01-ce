// codechi:test rit
use std::collections::BTreeMap;

use fact_extraction_kit::FactSearchProjection;
use genius_locus_kit::kg_fact_search_projection_backfill_gateway;
use locus_kit::{drawer_operational::DrawerFeatureFlags, schema};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use uuid::Uuid;

#[test]
fn gate_c_search_projection_gateway() {
    let scratch = crate::scratch::ScratchDir::new("gateway");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: scratch.file("estate.db"), busy_timeout_secs: 5.0 },
    )).expect("sqlite storage");
    storage.open(&schema::schema()).expect("open current LocusKit schema");

    let drawer_id = "d-gateway";
    let subject = "Jack";
    let predicate = "birthday";
    let object = "June";
    let filed_at = "2024-01-01T00:00:00Z";
    let mut drawer_row: BTreeMap<String, TypedValue> = BTreeMap::new();
    drawer_row.insert("id".into(), TypedValue::Text(drawer_id.into()));
    drawer_row.insert("content".into(), TypedValue::Text("Jack's birthday is in June.".into()));
    drawer_row.insert("parent_node_id".into(), TypedValue::Text("n1".into()));
    drawer_row.insert("addedBy".into(), TypedValue::Text("test".into()));
    drawer_row.insert("filedAt".into(), TypedValue::Text(filed_at.into()));
    drawer_row.insert("eventTime".into(), TypedValue::Text(filed_at.into()));
    drawer_row.insert("embeddingModelID".into(), TypedValue::Text("t1".into()));
    drawer_row.insert("provenance".into(), TypedValue::Int(0));
    drawer_row.insert("adjectiveBitmap".into(), TypedValue::Int(0));
    drawer_row.insert("operationalBitmap".into(), TypedValue::Int(DrawerFeatureFlags::FACTS_EXTRACTED));
    drawer_row.insert("lineageID".into(), TypedValue::Text(String::new()));
    drawer_row.insert("udcCode".into(), TypedValue::Text(String::new()));
    storage.row_store().insert("drawers", drawer_row).expect("insert drawer");

    let mut fact_row: BTreeMap<String, TypedValue> = BTreeMap::new();
    fact_row.insert("id".into(), TypedValue::Text("f-gateway".into()));
    fact_row.insert("subject".into(), TypedValue::Text(subject.into()));
    fact_row.insert("predicate".into(), TypedValue::Text(predicate.into()));
    fact_row.insert("object".into(), TypedValue::Text(object.into()));
    fact_row.insert("sourceDrawerID".into(), TypedValue::Text(drawer_id.into()));
    fact_row.insert("adjectiveBitmap".into(), TypedValue::Int(0));
    fact_row.insert("operationalBitmap".into(), TypedValue::Int(0));
    fact_row.insert("provenanceBitmap".into(), TypedValue::Int(0));
    fact_row.insert("filedAt".into(), TypedValue::Text(filed_at.into()));
    for column in [
        "addedBy", "foreignSourceKey", "foreignRecordID", "evidenceQuote", "sourceDigest",
        "extractorProviderID", "extractorModelID", "extractorModelVersion", "extractionSchemaVersion",
        "searchProjection", "searchProjectionVersion",
    ] {
        fact_row.insert(column.into(), TypedValue::Text(String::new()));
    }
    storage.row_store().insert("kg_facts", fact_row).expect("insert fact");

    let rows_before = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
    assert_eq!(rows_before.len(), 1, "one fact before gateway");
    assert_eq!(
        rows_before[0].get("searchProjection"),
        Some(&TypedValue::Text(String::new())),
        "searchProjection must be empty before the gateway runs"
    );
    assert_eq!(
        rows_before[0].get("searchProjectionVersion"),
        Some(&TypedValue::Text(String::new())),
        "searchProjectionVersion must be empty before the gateway runs"
    );

    let report = kg_fact_search_projection_backfill_gateway::run(&storage)
        .expect("gateway run");
    assert_eq!(report.scanned, 1, "gateway must scan the one unprojected fact");
    assert_eq!(report.updated, 1, "gateway must update the one unprojected fact");

    let rows_after = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
    assert_eq!(rows_after.len(), 1, "fact count unchanged after gateway");
    let row = &rows_after[0];
    let expected_projection = FactSearchProjection::build(subject, predicate, object, &[]);
    assert_eq!(
        row.get("searchProjection"),
        Some(&TypedValue::Text(expected_projection.clone())),
        "searchProjection must equal FactSearchProjection::build(s,p,o,&[])"
    );
    assert_eq!(
        row.get("searchProjectionVersion"),
        Some(&TypedValue::Text(FactSearchProjection::VERSION.into())),
        "searchProjectionVersion must equal FactSearchProjection::VERSION (the constant)"
    );

    storage.close().unwrap();
}
