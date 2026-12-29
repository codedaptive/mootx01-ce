use crate::counts_support::counts_store_at;
use crate::shared_rows_retained_index::open_sqlite;
use crate::support::schema_test_storage;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit::schema_upgrade_seam::invalidate_all_counts_into;
use persistence_kit_schema_migrations::{migrate_schema, mint_schema_upgrade_admission};

#[test]
fn fresh_and_migrated_v4_converge() {
    let current = CorpusProviderCountsStore::schema_declaration();
    let terms = [("delta", 10_u8), ("epsilon", 11), ("zeta", 12)].map(|(term, seed)| (term.to_string(), vec![seed; 8]));

    let (fresh_scratch, fresh) = schema_test_storage("conv-fresh");
    fresh.migrate(&current).unwrap();
    let (migrated_scratch, migrated) = counts_store_at(3);
    migrate_schema(migrated.as_ref(), &current, Some(&mint_schema_upgrade_admission())).unwrap();
    invalidate_all_counts_into(&migrated.row_store()).unwrap();

    for (tag, scratch, storage) in [("fresh", fresh_scratch, fresh), ("migrated", migrated_scratch, migrated)] {
        let rows = storage.row_store();
        CorpusProviderCountsStore::new(storage)
            .replace_term_payloads_into("random-indexing-v1", &terms, &rows)
            .unwrap();
        drop(rows);

        let reopened = open_sqlite(&scratch.file("estate.sqlite3"));
        reopened.open_existing(&current).unwrap();
        let mut loaded = CorpusProviderCountsStore::new(reopened).load_term_payloads("random-indexing-v1").unwrap();
        loaded.sort();
        assert_eq!(loaded, terms, "{tag}");
    }
}
