use crate::historical::{historical_schema, insert_row};
use crate::scratch::ScratchDir;
use locus_kit::error::LocusKitError;
use locus_kit_schema_migrations::{upgrade_locus_kit_schema, LocusKitSchemaUpgradeError};
use persistence_kit::inmemory::InMemoryStorage;
use crate::support::{sqlite, FailingStorage};
use persistence_kit::{Storage, StorageError, TypedValue};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use uuid::Uuid;

#[test]
fn identity_update_failure_rolls_back_the_first_hop() {
    let scratch = ScratchDir::new("identity-rollback");
    let sqlite = sqlite(&scratch.file("estate.sqlite"));
    let memory = InMemoryStorage::with_estate(Uuid::new_v4());
    let backends: [&dyn Storage; 2] = [&memory, &sqlite];
    for base in backends {
        let old = historical_schema(10);
        base.open(&old).unwrap();
        insert_row(base, &old, "kg_facts", &[
            ("id", TypedValue::Text("00000000-0000-4000-8000-000000000002".into())),
            ("sourceDrawerID", TypedValue::Text("mootx01".into())),
        ]);
        let admission = mint_schema_upgrade_admission();
        let result = upgrade_locus_kit_schema(&FailingStorage(base), Some(&admission), &|_: &str| Uuid::nil(), 25);
        assert!(matches!(result, Err(LocusKitSchemaUpgradeError::LocusKit(LocusKitError::Storage(
            StorageError::ConstraintViolation { ref detail }
        ))) if detail == "identity update refused"), "{result:?}");
        assert_eq!(base.current_schema_version_for("LocusKit").unwrap(), 10);
        let rows = base.row_store().query("kg_facts", None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].get("addedBy").is_none());
        assert_eq!(rows[0].get("sourceDrawerID"), Some(&TypedValue::Text("mootx01".into())));
    }
}
