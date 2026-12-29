// codechi:test rit

use locus_kit::schema::SCHEMA_VERSION;
use super::schema_10::schema_10;
use super::support::*;

#[test]
fn schema_10_estate_lands_at_current_with_only_surviving_deltas() {
    let db = TempDb::new();
    {
        let storage = open(&db.path);
        storage.open(&schema_10()).expect("stamp schema 10");
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 10);
        storage.close().unwrap();
    }
    let storage = open(&db.path);
    crate::support::upgrade(storage.as_ref());
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 25);

    assert!(columns_exist(&storage, "encoder_models", &["model_id", "is_active"]), "encoder_models present");
    assert!(columns_exist(&storage, "drawers", &["ssc_facts"]), "ssc_facts present");
    assert!(columns_exist(&storage, "fact_extractor_models", &["recipe_id", "is_active"]));
    assert!(columns_exist(&storage, "kg_facts", &[
        "evidenceQuote", "evidenceStart", "evidenceEnd", "sourceDigest",
        "extractorProviderID", "extractorModelID", "searchProjection", "searchProjectionVersion",
    ]));
    assert!(columns_exist(&storage, "drawers", &["subject", "subject_pipeline_version", "subject_at"]));
    assert!(columns_exist(&storage, "kg_facts", &["addedBy", "foreignSourceKey", "foreignRecordID"]));
    assert!(columns_exist(&storage, "container_fingerprints", &["operationalAND"]));
    assert!(columns_exist(&storage, "recall_trace", &["door", "composition", "laneRanks"]));
    assert!(!columns_exist(&storage, "drawers", &["distilled"]), "distilled must not appear");
    assert!(!columns_exist(&storage, "drawers", &["distilled_source_digest"]));
    assert!(!columns_exist(&storage, "drawers", &["adornment"]));
    assert!(storage.table_exists("drawers").unwrap(), "drawers must exist");
    assert!(!storage.table_exists("adornments").unwrap(), "adornments table must not appear");
    assert!(!storage.table_exists("adornment_minters").unwrap(), "adornment_minters must not appear");
    storage.close().unwrap();
}
