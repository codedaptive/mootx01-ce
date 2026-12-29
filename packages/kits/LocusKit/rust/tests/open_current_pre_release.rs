use crate::scratch::ScratchDir;
use locus_kit::{error::LocusKitError, schema};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

#[test]
fn a_pre_release_estate_at_12_is_refused_and_not_stamped_current() {
    let scratch = ScratchDir::new("pre-release");
    let config = || EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: scratch.file("beta.sqlite"), busy_timeout_secs: 5.0,
    });
    let mut beta = schema::schema();
    beta.version = 12;
    beta.indices.clear();
    let drawers = beta.tables.iter_mut().find(|t| t.name == "drawers").unwrap();
    drawers.columns.retain(|c| c.name != "ssc_facts");
    let stamp = SqliteStorage::new(config()).unwrap();
    stamp.open(&beta).unwrap();
    stamp.close().unwrap();
    let storage = SqliteStorage::new(config()).unwrap();
    assert_eq!(schema::open_current(&storage, false),
        Err(LocusKitError::MigrationRequired { stored: 12, required: 25 }));
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 12);
    let values = std::collections::BTreeMap::from([("ssc_facts".into(), persistence_kit::TypedValue::Null)]);
    assert!(storage.row_store().update("drawers", values, &persistence_kit::StoragePredicate::IsFalse).is_err());
}
