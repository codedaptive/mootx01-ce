// codechi:test zit
use crate::historical::{historical_schema, insert_row};
use crate::scratch::ScratchDir;
use locus_kit_schema_migrations::upgrade_locus_kit_schema;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, TypedValue};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use uuid::Uuid;

const LOWER: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const UPPER: &str = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D";

#[test]
fn source_identity_join_matches_other_spelling() {
    check_join(&[(UPPER, 16 << 6)], &[(LOWER, 16 << 6)]);
}

#[test]
fn source_identity_join_prefers_exact_physical_copy() {
    let copies = [(LOWER, 16 << 6), (UPPER, 32 << 6)];
    check_join(&copies, &copies);
}

fn check_join(drawers: &[(&str, i64)], facts: &[(&str, i64)]) {
    let scratch = ScratchDir::new("id-lookup");
    let sqlite = SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: scratch.file("lookup.sqlite"), busy_timeout_secs: 5.0,
    })).unwrap();
    let memory = InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory));
    let backends: [&dyn Storage; 2] = [&memory, &sqlite];
    for storage in backends {
        let old = historical_schema(10);
        storage.open(&old).unwrap();
        for &(id, bitmap) in drawers {
            insert_row(storage, &old, "drawers", &[
                ("id", TypedValue::Text(id.into())), ("adjectiveBitmap", TypedValue::Bitmap(bitmap)),
            ]);
        }
        for &(source, _) in facts {
            insert_row(storage, &old, "kg_facts", &[
                ("id", TypedValue::Text(Uuid::new_v4().to_string())),
                ("sourceDrawerID", TypedValue::Text(source.into())),
            ]);
        }
        let admission = mint_schema_upgrade_admission();
        let report = upgrade_locus_kit_schema(storage, Some(&admission), &|_: &str| Uuid::nil(), 19).unwrap();
        assert_eq!(report.hops_applied, [19]);
        let identity = report.identity_backfill.unwrap();
        assert_eq!(identity.local_drawer_ids, facts.len());
        assert_eq!(identity.inheritance_applied, facts.len());
        let rows = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
        for &(source, bitmap) in facts {
            let fact = rows.iter().find(|r| r.get("sourceDrawerID") == Some(&TypedValue::Text(source.into()))).unwrap();
            assert_eq!(fact.get("adjectiveBitmap"), Some(&TypedValue::Bitmap(bitmap)));
        }
    }
}
