use crate::support::{schema_test_storage, version};
use crate::upgrade_support::upgrade;
use corpus_kit::{BasisStore, PersistedBasis};
use corpus_kit_schema_migrations::legacy_profiles::{legacy_attached_profile, legacy_standalone_profile};
use persistence_kit::{Column, ColumnDeclaration, OrderClause, SchemaDeclaration, Storage, TableDeclaration, TypedValue};
use persistence_kit_schema_migrations::{migrate_schema, mint_schema_upgrade_admission};
use std::collections::BTreeMap;

const TEST_CHUNK_LIMIT: usize = 16;
const NOW_SECS: i64 = 1_750_000_000;
const MODEL_ID: &str = "test-model-v1";
const MODEL_VERSION: &str = "1.0.0";

fn upgrade_basis(storage: &dyn Storage) {
    migrate_schema(storage, &BasisStore::schema_declaration(), Some(&mint_schema_upgrade_admission())).unwrap();
}

fn make_basis(size: usize) -> Vec<u8> {
    (0..size).map(|i| (i % 251) as u8).collect()
}

fn make_row(basis: Vec<u8>, trained_chunk_count: usize) -> PersistedBasis {
    PersistedBasis {
        model_id: MODEL_ID.into(),
        model_version: MODEL_VERSION.into(),
        basis,
        trained_at_secs: NOW_SECS,
        trained_chunk_count,
    }
}

#[test]
fn upgraded_estate_accepts_multi_part_writes() {
    let (_scratch, storage) = schema_test_storage("basis-v2");
    let legacy = SchemaDeclaration::new("CorpusKitBasis", 2, vec![TableDeclaration::new(
        "corpus_provider_basis",
        vec![
            ColumnDeclaration::text("model_id"),
            ColumnDeclaration::text("model_version"),
            ColumnDeclaration::blob("basis"),
            ColumnDeclaration::timestamp("trained_at"),
            ColumnDeclaration::int("trained_chunk_count"),
            ColumnDeclaration::json("ext").nullable(),
        ],
        vec!["model_id".into(), "model_version".into()],
    )]);
    storage.migrate(&legacy).expect("migrate v2");
    let legacy_bytes = make_basis(10);
    storage.row_store().insert("corpus_provider_basis", BTreeMap::from([
        ("model_id".into(), TypedValue::Text(MODEL_ID.into())),
        ("model_version".into(), TypedValue::Text(MODEL_VERSION.into())),
        ("basis".into(), TypedValue::Blob(legacy_bytes.clone())),
        ("trained_at".into(), TypedValue::Timestamp(NOW_SECS * 1000)),
        ("trained_chunk_count".into(), TypedValue::Int(3)),
    ])).expect("insert legacy basis");
    upgrade_basis(storage.as_ref());
    let store = BasisStore::with_chunk_limit(storage.clone(), TEST_CHUNK_LIMIT);
    let loaded = store.load(MODEL_ID, MODEL_VERSION).expect("load legacy").expect("legacy exists");
    assert_eq!(loaded.basis, legacy_bytes);
    assert_eq!(loaded.trained_at_secs, NOW_SECS);
    assert_eq!(loaded.trained_chunk_count, 3);

    let replacement = make_basis(40);
    store.upsert(&make_row(replacement.clone(), 7)).expect("multi-part upsert");
    let loaded = store.load(MODEL_ID, MODEL_VERSION).expect("load replacement").expect("replacement exists");
    assert_eq!(loaded.basis, replacement);
    assert_eq!(loaded.trained_chunk_count, 7);
    assert_eq!(storage.row_store().count("corpus_provider_basis", None).expect("count parts"), 3);
}

#[test]
fn upgraded_estate_keeps_multi_part_basis_across_v4_rebuild() {
    let (_scratch, storage) = schema_test_storage("basis-v3");
    let ledger_v3 = SchemaDeclaration { version: 3, migrations: Vec::new(), ..BasisStore::schema_declaration() };
    storage.migrate(&ledger_v3).expect("migrate to v3");
    let basis = make_basis(50);
    BasisStore::with_chunk_limit(storage.clone(), TEST_CHUNK_LIMIT)
        .upsert(&make_row(basis.clone(), 5))
        .expect("upsert at v3");
    let rows = storage.row_store().query("corpus_provider_basis", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 4);

    upgrade_basis(storage.as_ref());

    let rows = storage.row_store().query("corpus_provider_basis", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 4, "every part row survives the rebuild");
    let loaded = BasisStore::with_chunk_limit(storage.clone(), TEST_CHUNK_LIMIT)
        .load(MODEL_ID, MODEL_VERSION)
        .expect("load")
        .expect("basis must exist");
    assert_eq!(loaded.basis, basis, "the multi-part basis reassembles byte for byte after the rebuild");
    assert_eq!(loaded.trained_chunk_count, 5);
}

#[test]
fn basis_meta_hop_fills_one_row_per_basis_from_part_zero() {
    const STANDALONE: i32 = if cfg!(feature = "standalone-passages") { 20 } else { 19 };
    for (current, stored) in [
        (BasisStore::schema_declaration(), 4),
        (legacy_attached_profile(), 16),
        (legacy_standalone_profile(false), STANDALONE),
    ] {
        for populated in [true, false] {
            let kit = current.kit_id.as_str();
            let (_scratch, storage) = schema_test_storage("basis-meta");
            let mut previous = current.clone();
            previous.version = stored;
            previous.migrations.clear();
            previous.tables.retain(|table| table.name != "corpus_provider_basis_meta");
            storage.migrate(&previous).unwrap();
            if populated {
                for (model, part, trained_at, trained) in [
                    ("multi", 2, 1_760_000_000_000, 5),
                    ("multi", 0, 1_750_000_000_000, 42),
                    ("multi", 1, 1_760_000_000_000, 5),
                    ("single", 0, 1_740_000_000_000, 17),
                ] {
                    storage.row_store().insert("corpus_provider_basis", BTreeMap::from([
                        ("model_id".into(), TypedValue::Text(model.into())),
                        ("model_version".into(), TypedValue::Text(MODEL_VERSION.into())),
                        ("part_index".into(), TypedValue::Int(part)),
                        ("basis".into(), TypedValue::Blob(vec![1; 8])),
                        ("trained_at".into(), TypedValue::Timestamp(trained_at)),
                        ("trained_chunk_count".into(), TypedValue::Int(trained)),
                    ])).unwrap();
                }
            }
            assert!(!storage.table_exists("corpus_provider_basis_meta").unwrap(), "{kit}");

            upgrade(storage.clone()).unwrap();

            assert_eq!(version(storage.as_ref(), kit), stored + 1);
            let order = [OrderClause::ascending(Column::new("corpus_provider_basis_meta", "model_id"))];
            let rows: Vec<_> = storage.row_store()
                .query("corpus_provider_basis_meta", None, &order, None, None).unwrap()
                .into_iter().map(|row| row.values).collect();
            let expected: Vec<BTreeMap<String, TypedValue>> = [
                ("multi", 1_750_000_000_000, 42), ("single", 1_740_000_000_000, 17),
            ].into_iter().filter(|_| populated).map(|(model, trained_at, trained)| BTreeMap::from([
                ("model_id".into(), TypedValue::Text(model.into())),
                ("model_version".into(), TypedValue::Text(MODEL_VERSION.into())),
                ("trained_at".into(), TypedValue::Timestamp(trained_at)),
                ("trained_chunk_count".into(), TypedValue::Int(trained)),
            ])).collect();
            assert_eq!(rows, expected, "{kit}, populated: {populated}");
        }
    }
}
