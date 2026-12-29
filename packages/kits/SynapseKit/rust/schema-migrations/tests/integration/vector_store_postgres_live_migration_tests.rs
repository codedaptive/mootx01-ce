use crate::support::postgres_live::{catalog, storage, v5_declaration, v5_row, FreshDatabase};
use persistence_kit::pg_test_support::pg_base_url;
use persistence_kit::{Storage, StorageError, TypedValue};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use synapse_kit_schema_migrations::{upgrade_synapse_kit_schema, SynapseKitDeclarationUpgrade};
use synapsekit::VectorStore;
use uuid::Uuid;

const EXPECTED_CATALOG: [&str; 10] = [
    "column hnsw_graph.generation bigint NO 0",
    "column vectors.generation bigint NO 0",
    "index idx_vectors_filed_at_item",
    "index idx_vectors_item",
    "index idx_vectors_item_model_kind_generation",
    "index idx_vectors_model_generation",
    "index idx_vectors_model_item",
    "table vector_generations",
    "unique vectors_item_id_vector_index_model_id_generation_key UNIQUE (item_id, vector_index, model_id, generation)",
    "version 7",
];

#[test]
fn live_v5_estate_migrates_to_the_declared_schema() {
    let Some(admin) = pg_base_url("live_v5_estate_migrates_to_the_declared_schema") else {
        return;
    };
    let db = FreshDatabase::new(&admin);
    let item_id = format!("item-{}", Uuid::new_v4());
    let row_id = Uuid::new_v4();

    {
        let storage = storage(&db.url);
        storage.open(&v5_declaration()).expect("open the v5 estate");
        storage
            .row_store()
            .insert("vectors", v5_row(row_id, &item_id))
            .expect("insert a v5 row");
        storage.close().expect("close the v5 estate");
    }

    let storage = storage(&db.url);
    let report = upgrade_synapse_kit_schema(&storage, Some(&mint_schema_upgrade_admission()))
        .expect("upgrade the v5 estate");
    assert_eq!(
        report.vector_store,
        SynapseKitDeclarationUpgrade {
            kit_id: "SynapseKit".into(),
            stored_version: 5,
            reached_version: 7,
        }
    );
    storage
        .open(&VectorStore::schema_declaration())
        .expect("open the upgraded estate at the declared schema");
    let rows = storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors");

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Uuid(row_id)));
    assert_eq!(rows[0].get("generation"), Some(&TypedValue::Int(0)));

    let mut shadow = v5_row(Uuid::new_v4(), &item_id);
    shadow.insert("generation".into(), TypedValue::Int(1));
    storage
        .row_store()
        .insert("vectors", shadow)
        .expect("a generation-1 row beside the generation-0 row");
    let mut duplicate = v5_row(Uuid::new_v4(), &item_id);
    duplicate.insert("generation".into(), TypedValue::Int(1));
    let refused = storage.row_store().insert("vectors", duplicate);
    assert!(
        matches!(refused, Err(StorageError::DuplicateKey { .. })),
        "a second generation-1 row is refused, got {refused:?}"
    );
    storage.close().expect("close the migrated estate");

    assert_eq!(catalog(&db.url), EXPECTED_CATALOG);
}

#[test]
fn live_fresh_estate_ends_with_the_same_catalog() {
    let Some(admin) = pg_base_url("live_fresh_estate_ends_with_the_same_catalog") else {
        return;
    };
    let db = FreshDatabase::new(&admin);
    let storage = storage(&db.url);
    storage
        .open(&VectorStore::schema_declaration())
        .expect("open a fresh estate at the declared schema");
    storage.close().expect("close the fresh estate");

    assert_eq!(catalog(&db.url), EXPECTED_CATALOG);
}
