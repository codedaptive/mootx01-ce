// codechi:test rit
//! C5a and C5b: the store declares its payload table, and a missing one is `Unavailable`.

use std::sync::Arc;

use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit_providers::wing_lexicon_store::{WingLexiconError, WingLexiconStore};
use uuid::Uuid;

use crate::scratch::ScratchDir;

use super::refusing_storage::RefusingStorage;
use super::support::*;

// ── C5 gates ───────────────────────────────────────────────────────────────

/// C5a (red until the store declares its payload table). Over an estate where the payload
/// table was enrolled and a rebuild wrote payload rows, a new `WingLexiconStore` over a
/// FRESH instance wrapped in `RefusingStorage` (counts, references and basis declared on
/// the wrapper; the payload table not) declares the payload table itself and returns the
/// neighbours the rebuild wrote.
#[test]
fn store_on_a_fresh_instance_declares_its_payload_and_returns_neighbours() {
    let scratch = ScratchDir::new("wing-lexicon-declared-reads");
    let path = scratch.file("estate.sqlite3");
    let estate = Uuid::new_v4();
    let expected = rebuilt_estate(&path, estate);

    let fresh = RefusingStorage::wrap(sqlite(&path, estate));
    fresh.open_existing(&CorpusProviderCountsStore::schema_declaration()).expect("declare count tables");
    fresh.open_existing(&BasisStore::schema_declaration()).expect("declare basis tables");
    let store = WingLexiconStore::new(fresh);
    let read = store
        .neighbours(WING, TERM, 8)
        .expect("a store on a fresh instance must declare its payload table before reading it");
    assert_eq!(read, expected, "the fresh store returns the neighbours the rebuild wrote");
}

/// C5b (red until the store declares its payload table). A store over an instance whose
/// estate has no payload table, but whose counts row names a built generation, reports
/// the store's typed `Unavailable` from `neighbours`, not a raw storage error. The counts
/// row is the one a real rebuild wrote, copied through the counts store.
#[test]
fn store_over_an_instance_without_the_payload_table_is_unavailable() {
    let scratch = ScratchDir::new("wing-lexicon-no-payload");
    let built = scratch.file("built.sqlite3");
    let estate = Uuid::new_v4();
    rebuilt_estate(&built, estate);
    let model_id = WingLexiconStore::model_id(WING).expect("wing model id");
    let built_storage = sqlite(&built, estate);
    built_storage.open_existing(&CorpusProviderCountsStore::schema_declaration()).expect("declare count tables");
    let row = CorpusProviderCountsStore::new(built_storage)
        .load(&model_id, "wing-lexicon-current-v1")
        .expect("read the built counts row")
        .expect("the rebuild wrote a counts row");

    let bare = migrated(&scratch.file("bare.sqlite3"), Uuid::new_v4(), false);
    CorpusProviderCountsStore::new(Arc::clone(&bare)).upsert(&row).expect("copy the counts row");
    assert!(!bare.table_exists(PAYLOAD_TABLE).expect("table_exists"),
        "precondition: the estate has no payload table");

    let result = WingLexiconStore::new(bare).neighbours(WING, TERM, 8);
    assert_eq!(result, Err(WingLexiconError::Unavailable),
        "a missing payload table is the store's typed Unavailable, not a raw storage error");
}
