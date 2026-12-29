// codechi:test rit
use crate::scratch::ScratchDir;
use locus_kit_schema_migrations::{upgrade_locus_kit_schema, SUPPORTED_UPGRADE_FLOOR};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

#[test]
fn schema_10_estate_gains_columns_and_migrates() {
    let scratch = ScratchDir::new("kgbackfill-migration");
    let path = scratch.path().join("estate.sqlite");

    let mut v10 = locus_kit::schema::schema();
    v10.version = SUPPORTED_UPGRADE_FLOOR;
    v10.migrations.clear();
    let post_v10 = [
        "addedBy", "foreignSourceKey", "foreignRecordID", "evidenceQuote",
        "evidenceStart", "evidenceEnd", "evidenceStartUTF8Byte",
        "evidenceEndUTF8Byte", "sourceDigest", "extractorProviderID",
        "extractorModelID", "extractorModelVersion", "extractionSchemaVersion",
        "searchProjection", "searchProjectionVersion",
    ];
    for table in v10.tables.iter_mut().filter(|t| t.name == "kg_facts") {
        table.columns.retain(|c| !post_v10.contains(&c.name.as_str()));
    }
    v10.tables.retain(|table| table.name != "fact_extractor_models");

    {
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.display().to_string(),
                busy_timeout_secs: 5.0,
            },
        );
        let storage = SqliteStorage::new(config).unwrap();
        storage.open(&v10).unwrap();
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("id".into(), TypedValue::Text("f-host".into()));
        values.insert("subject".into(), TypedValue::Text("fleet".into()));
        values.insert("predicate".into(), TypedValue::Text("works_with".into()));
        values.insert("object".into(), TypedValue::Text("skippy".into()));
        values.insert("sourceDrawerID".into(), TypedValue::Text("mootx01".into()));
        values.insert("adjectiveBitmap".into(), TypedValue::Bitmap(0));
        values.insert("operationalBitmap".into(), TypedValue::Bitmap(0));
        values.insert("provenanceBitmap".into(), TypedValue::Bitmap(0));
        values.insert("filedAt".into(), TypedValue::Timestamp(1_700_000_000_000));
        storage.row_store().insert("kg_facts", values).unwrap();
        let _ = storage.close();
    }

    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.display().to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).unwrap();
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let report = upgrade_locus_kit_schema(&storage, Some(&admission), &|_: &str| Uuid::nil(), 25)
        .unwrap().identity_backfill.unwrap();

    assert_eq!(report.scanned, 1);
    assert_eq!(report.host_identities, 1);
    assert_eq!(report.unclassified, 0);
    let rows = storage
        .row_store()
        .query("kg_facts", None, &[], None, None)
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("addedBy"), Some(&TypedValue::Text("mootx01".into())));
    assert_eq!(rows[0].get("sourceDrawerID"), Some(&TypedValue::Text(String::new())));
    let _ = storage.close();
}
