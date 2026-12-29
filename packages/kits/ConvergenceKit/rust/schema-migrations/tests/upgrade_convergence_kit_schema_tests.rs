use crate::support::*;
use convergence_kit::fed_sync_schema_declaration;
use convergence_kit_schema_migrations::upgrade_convergence_kit_schema;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, SchemaMigrationError};
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn refuses_without_admission_before_any_storage_call() {
    let base = Arc::new(opened(InMemoryStorage::with_estate(Uuid::new_v4())));
    plant_v7(&*base);
    let recorder = Recorder::new(base.clone());

    let error = upgrade_convergence_kit_schema(&recorder, None).expect_err("an upgrade without admission is refused");

    assert!(matches!(error, SchemaMigrationError::NotAdmitted(_)), "{error:?}");
    assert!(error.to_string().contains("mootx01 upgrade"), "{error}");
    assert_eq!(recorder.calls(), Vec::<String>::new());
    assert_eq!(base.current_schema_version_for("ConvergenceKitFederation").expect("read the version"), 7);
}

#[test]
fn upgrades_older_side_schemas_without_filling_rows() {
    let scratch = Scratch::create();
    let wrapped_scratch = Scratch::create();
    let stores: [(&str, Box<dyn Storage>); 3] = [
        ("SQLite", Box::new(opened(scratch.sqlite()))),
        ("InMemory", Box::new(opened(InMemoryStorage::with_estate(Uuid::new_v4())))),
        ("wrapped SQLite", Box::new(Recorder::new(Arc::new(opened(wrapped_scratch.sqlite()))))),
    ];
    for (label, storage) in stores {
        plant_v7(&*storage);
        let queued = storage.row_store().query("_fed_outbox", None, &[], None, None).expect("read the queued row");

        let upgrades = upgrade_convergence_kit_schema(&*storage, Some(&mint_schema_upgrade_admission()))
            .unwrap_or_else(|error| panic!("{label}: upgrade: {error}"));

        assert_eq!(upgrades, vec![outcome("ConvergenceKitFederation", 7, 8)], "{label}");
        let version = storage.current_schema_version_for("ConvergenceKitFederation").expect("read the version");
        assert_eq!(version, 8, "{label}");
        assert!(storage.table_exists("_fed_outbound_fence").expect("check the fence"), "{label}: the fence exists");
        let rows = storage.row_store();
        assert_eq!(rows.count("_fed_outbound_fence", None).expect("count the fence"), 0, "{label}: the fence is empty");
        assert_eq!(rows.count("_fed_outbox", None).expect("count the outbox"), 1, "{label}: the queued row is kept");
        let after = rows.query("_fed_outbox", None, &[], None, None).expect("read the kept row");
        assert_eq!(after[0].values, queued[0].values, "{label}: the queued row is unchanged");
    }
}

#[test]
fn reads_only_the_ledger_at_the_declared_versions() {
    let base = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    base.open(&fed_sync_schema_declaration()).expect("open the Federation side declaration");
    let recorder = Recorder::new(base.clone());

    let upgrades = upgrade_convergence_kit_schema(&recorder, Some(&mint_schema_upgrade_admission())).expect("upgrade");

    assert_eq!(upgrades, vec![outcome("ConvergenceKitFederation", 8, 8)]);
    assert_eq!(recorder.calls(), vec!["current_schema_version_for(ConvergenceKitFederation)".to_string()]);
}

#[test]
fn leaves_declarations_without_a_ledger_row_alone() {
    let base = Arc::new(opened(InMemoryStorage::with_estate(Uuid::new_v4())));
    let recorder = Recorder::new(base.clone());

    let upgrades = upgrade_convergence_kit_schema(&recorder, Some(&mint_schema_upgrade_admission())).expect("upgrade");

    assert_eq!(upgrades, vec![outcome("ConvergenceKitFederation", 0, 0)]);
    assert_eq!(recorder.calls(), vec!["current_schema_version_for(ConvergenceKitFederation)".to_string()]);
    for table in FED_TABLES {
        assert!(!base.table_exists(table).expect("check a side table"), "{table}");
    }
}
