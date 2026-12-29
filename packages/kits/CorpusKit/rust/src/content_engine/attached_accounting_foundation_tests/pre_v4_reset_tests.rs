// Whole-store resets must not require a schema upgrade.

use super::provider_fixtures::overwrite_counts_blob;
use super::storage_fixtures::plain_storage;
use super::test_constants::{MODEL_VERSION, SPLIT_MODEL};
use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
use persistence_kit::SchemaDeclaration;
use std::sync::Arc;

#[test]
fn whole_reset_pre_v4_store_cases() {
    for (version, table_count) in [(2, 2), (3, 3)] {
        let storage = plain_storage();
        // The declaration starts with counts and references, then adds vocabulary at v3.
        let mut schema = CorpusProviderCountsStore::schema_declaration();
        schema.tables.truncate(table_count);
        storage
            .migrate(&SchemaDeclaration::new("CorpusKitCounts", version, schema.tables))
            .expect("create pre-v4 counts store");
        let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
        let rows = storage.row_store();
        overwrite_counts_blob(&counts, SPLIT_MODEL, vec![1]);
        if version == 3 {
            counts
                .replace_vocab_into(SPLIT_MODEL, MODEL_VERSION, &[("term".into(), vec![2])], &rows)
                .expect("seed v3 vocabulary");
        }

        let result = counts.delete_all();
        assert!(result.is_ok(), "v{version} reset: {result:?}");
        for table in ["corpus_provider_counts", "corpus_provider_vocab"].iter().take(table_count - 1) {
            assert_eq!(rows.query(table, None, &[], None, None).unwrap().len(), 0, "v{version} {table}");
        }
        for table in ["corpus_provider_term_dictionary", "corpus_provider_term_payload"] {
            assert!(!storage.table_exists(table).unwrap(), "v{version} {table}");
        }
    }
}
