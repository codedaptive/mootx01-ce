use crate::scratch::ScratchDir;
use crate::support::schema_test_storage;
use crate::upgrade_support::declare_manifest;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use persistence_kit::{SchemaDeclaration, Storage, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

const FIRST_VERSION: [(&str, i32); 5] = [
    ("corpus_provider_counts", 1),
    ("corpus_provider_count_references", 2),
    ("corpus_provider_vocab", 3),
    ("corpus_provider_term_dictionary", 4),
    ("corpus_provider_term_payload", 4),
];

pub(crate) fn counts_store_at(version: i32) -> (ScratchDir, Arc<dyn Storage>) {
    counts_store(version, true)
}

pub(crate) fn counts_store_without_manifest(version: i32) -> (ScratchDir, Arc<dyn Storage>) {
    counts_store(version, false)
}

fn counts_store(version: i32, with_manifest: bool) -> (ScratchDir, Arc<dyn Storage>) {
    let (scratch, storage) = schema_test_storage(&format!("counts-v{version}"));
    let mut tables = CorpusProviderCountsStore::schema_declaration().tables;
    tables.retain(|table| FIRST_VERSION.iter().any(|(name, first)| *name == table.name && *first <= version));
    storage.migrate(&SchemaDeclaration::new("CorpusKitCounts", version, tables)).unwrap();
    if with_manifest {
        declare_manifest(storage.as_ref());
    }
    let rows = storage.row_store();
    for (model, counts, documents, terms) in [("lsa-v1", 7, 7, 9), ("random-indexing-v1", 42, 42, 17)] {
        rows.insert("corpus_provider_counts", BTreeMap::from([
            ("model_id".into(), TypedValue::Text(model.into())),
            ("model_version".into(), TypedValue::Text("1.1.0".into())),
            ("counts".into(), TypedValue::Blob(vec![counts])),
            ("doc_count".into(), TypedValue::Int(documents)),
            ("vocab_size".into(), TypedValue::Int(terms)),
            ("updated_at".into(), TypedValue::Timestamp(1_600_000_000_000)),
        ])).unwrap();
    }
    if version >= 3 {
        rows.insert("corpus_provider_vocab", BTreeMap::from([
            ("model_id".into(), TypedValue::Text("random-indexing-v1".into())),
            ("model_version".into(), TypedValue::Text("1.1.0".into())),
            ("term".into(), TypedValue::Text("harbour".into())),
            ("vector".into(), TypedValue::Blob(vec![1, 2, 3])),
        ])).unwrap();
    }
    (scratch, storage)
}
