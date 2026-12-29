use corpus_kit::{CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource, CorpusContentStore, CorpusDocumentStore, CorpusIndexStateStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig};
use persistence_kit::{Column, OrderClause, StoragePredicate, TypedValue};
use std::{collections::BTreeMap, sync::Arc};
use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};
use crate::shared_rows_retained_index::{open_sqlite, NOW};
use crate::scratch::ScratchDir;

#[test]
fn open_deletes_undecodable_rows_of_retained_tombstones() {
    let mut results = Vec::new();
    for (column, value) in [
        ("model_id", TypedValue::Blob(vec![1, 2])),
        ("vector_index", TypedValue::Int(-1)),
        ("vector_index", TypedValue::Int(4_294_967_296)),
    ] {
        let scratch = ScratchDir::new("shared-undecodable");
        let path = scratch.file("estate.sqlite");
        let storage = open_sqlite(&path);
        crate::schema_store::migrate_standalone_profile(storage.as_ref(), false);
        let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
        let config = || CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent).unwrap();
        let engine = CorpusContentEngine::open(Arc::clone(&storage), config(), Arc::clone(&store) as Arc<dyn CorpusContentSource>, vec![EmbeddingModelConfig::Deterministic]).unwrap();
        store.put("alpha provider coverage", "drawer-a", NOW).unwrap();
        engine.index_content("drawer-a", NOW).unwrap();
        let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
        for vector_index in [0, 1] {
            claims.register_claim("other-consumer", &VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", vector_index), NOW).unwrap();
        }
        CorpusIndexStateStore::new(Arc::clone(&storage)).soft_remove("drawer-a", NOW, true).unwrap();
        // The tombstone's other rows of the model the foreign consumer claims.
        let claimed_rows = || -> Vec<BTreeMap<String, TypedValue>> {
            let predicate = StoragePredicate::all(vec![
                StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text("drawer-a".into())),
                StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("corpus-deterministic-v1".into())),
                StoragePredicate::Neq(Column::new("vectors", "vector_index"), TypedValue::Int(0)),
            ]);
            let order = ["vector_index", "generation"].map(|name| OrderClause::ascending(Column::new("vectors", name)));
            storage.row_store().query("vectors", Some(&predicate), &order, None, None).unwrap().into_iter().map(|row| row.values).collect()
        };
        let claimed_before = claimed_rows();
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text("drawer-a".into())),
            StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(0)),
        ]);
        assert_eq!(storage.row_store().update("vectors", BTreeMap::from([(column.into(), value.clone())]), &predicate).unwrap(), 1);
        drop(engine);
        let reopened = CorpusContentEngine::open(Arc::clone(&storage), config(), store as Arc<dyn CorpusContentSource>, vec![EmbeddingModelConfig::Deterministic])
            .and_then(|engine| engine.reconcile_configured_providers(NOW));
        let remaining = storage.row_store().query("vectors", Some(&StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text("drawer-a".into()))), &[], None, None).unwrap();
        let undecodable = remaining.iter().filter(|row| row.values.get(column) == Some(&value)).count();
        results.push((column, value, reopened.is_ok(), undecodable, claimed_before, claimed_rows()));
    }
    for (column, value, opened, undecodable, claimed_before, claimed_after) in results {
        assert!(opened, "open with {column}={value:?}");
        assert_eq!(undecodable, 0, "undecodable rows left with {column}={value:?}");
        assert!(!claimed_before.is_empty(), "no decodable claimed rows before {column}={value:?}");
        assert_eq!(claimed_after, claimed_before, "decodable claimed rows changed with {column}={value:?}");
    }
}
