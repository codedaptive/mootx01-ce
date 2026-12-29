use std::sync::Arc;

use corpus_kit::{BasisStore, CorpusContentStore, CorpusDocumentStore, CorpusIndexStateStore};
use super::setup::{open_engine, Fixture, MODEL, NOW};
use super::setup::{open_both, LSA, VERSION};

#[test]
fn settle_retrains_only_young_grown_slots() {
    for interrupted in [false, true] {
        let fixture = Fixture::new();
        let store = BasisStore::new(Arc::clone(&fixture.storage));
        let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
        let both = open_both(&fixture.storage);
        both.reindex(NOW + 1).unwrap();
        drop(both);
        for i in 0..48 {
            documents.put(&format!("orchard river forest unique{i}"), &format!("extra-{i}"), NOW + 2).unwrap();
        }
        fixture.engine.reindex(NOW + 3).unwrap();
        let stable = store.load(MODEL, VERSION).unwrap().unwrap();
        let young = store.load(LSA, VERSION).unwrap().unwrap();
        let stable_generation = fixture.vectors.serving_generation(MODEL).unwrap();
        let young_generation = fixture.vectors.serving_generation(LSA).unwrap();
        assert_eq!(stable.trained_chunk_count, 51);
        assert_eq!(young.trained_chunk_count, 3);
        if interrupted {
            let engine = open_engine(&fixture.storage);
            engine.arm_reindex_kill_before_publish();
            engine.reindex(NOW + 4).unwrap();
            assert!(fixture.vectors.building_shadow_generations().unwrap().contains_key(MODEL));
        }
        let both = open_both(&fixture.storage);
        documents.put("silver orchard blossoms garden meadow sunshine petals birds", "new", NOW + 5).unwrap();
        both.index_content("new", NOW + 6).unwrap();
        assert_eq!(store.load(LSA, VERSION).unwrap().unwrap().trained_chunk_count, 52, "interrupted={interrupted}");
        assert!(fixture.vectors.serving_generation(LSA).unwrap() > young_generation);
        let stable_after = store.load(MODEL, VERSION).unwrap().unwrap();
        assert_eq!(stable_after.trained_chunk_count, stable.trained_chunk_count);
        assert_eq!(stable_after.basis, stable.basis);
        assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), stable_generation);
        assert!(fixture.vectors.building_shadow_generations().unwrap().is_empty(), "interrupted={interrupted}");
    }
}

#[test]
fn settle_rewrites_every_slot_for_a_record_behind_its_source() {
    let fixture = Fixture::new();
    let store = BasisStore::new(Arc::clone(&fixture.storage));
    let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
    let both = open_both(&fixture.storage);
    both.reindex(NOW + 1).unwrap();
    drop(both);
    for i in 0..48 {
        documents.put(&format!("orchard river forest unique{i}"), &format!("extra-{i}"), NOW + 2).unwrap();
    }
    fixture.engine.reindex(NOW + 3).unwrap();
    let stable_basis = store.load(MODEL, VERSION).unwrap().unwrap().basis;
    let stable_generation = fixture.vectors.serving_generation(MODEL).unwrap();
    let old = fixture.vectors.vectors_for_item_ids(&["a".into()], MODEL, 0).unwrap().remove("a").unwrap().bytes;
    let new_text = "galaxy planet telescope astronomy supernova starlight";
    let edited = documents.put(new_text, "a", NOW + 4).unwrap();
    let both = open_both(&fixture.storage);
    assert!(both.index_content("b", NOW + 5).unwrap());
    assert_eq!(store.load(MODEL, VERSION).unwrap().unwrap().basis, stable_basis);
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), stable_generation);
    let current = fixture.vectors.vectors_for_item_ids(&["a".into()], MODEL, 0).unwrap().remove("a").unwrap().bytes;
    let checkpoint = CorpusIndexStateStore::new(Arc::clone(&fixture.storage)).state("a").unwrap().unwrap();
    assert_eq!(checkpoint.revision, edited.revision);
    assert!(current != old, "stable slot must re-embed the source's edited text");
    documents.put(new_text, "copy", NOW + 6).unwrap();
    assert!(both.index_content("copy", NOW + 7).unwrap());
    let expected = fixture.vectors.vectors_for_item_ids(&["copy".into()], MODEL, 0).unwrap().remove("copy").unwrap().bytes;
    assert!(current == expected, "edited record and newly indexed copy must have the same stable vector");
}

#[cfg(feature = "standalone-passages")]
#[test]
fn passage_settle_leaves_unselected_untrained_slot_alone() {
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use super::setup::open_passages;

    let storage: Arc<dyn persistence_kit::Storage> = Arc::new(
        persistence_kit::inmemory::InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let engine = open_passages(&storage, false);
    let documents = CorpusDocumentStore::new(Arc::clone(&storage));
    for (id, text) in [("a", "harbour ferry lantern tide anchor vessel quay water"),
                       ("b", "copper forest mountain trail river valley meadow sky")] {
        documents.put(text, id, NOW).unwrap();
    }
    engine.reindex(NOW).unwrap();
    documents.put("silver orchard blossoms garden meadow sunshine petals birds", "c", NOW + 1).unwrap();
    assert!(engine.index_content_structural("c", NOW + 2).unwrap());
    drop(engine);
    let both = Arc::new(open_passages(&storage, true));
    let bases = BasisStore::new(Arc::clone(&storage));
    assert_eq!(bases.trained_chunk_count(MODEL, VERSION).unwrap(), Some(2));
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), None);
    let lsa_rows = StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(LSA.into()));
    assert_eq!(storage.row_store().count("vectors", Some(&lsa_rows)).unwrap(), 0);
    // "a" is current, so this runs no first ingest outside the pass, only the
    // settle. Inside the pass first ingest takes no gate (pass_held), and a pass
    // trains its in-scope slots before re-embedding, so none is untrained there.
    assert!(both.index_content("a", NOW + 3).unwrap());
    assert_eq!(bases.trained_chunk_count(MODEL, VERSION).unwrap(), Some(3));
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), None, "settle must not train the unselected slot");
    assert!(bases.load(LSA, VERSION).unwrap().is_none(), "settle must not persist an unselected basis");
    assert_eq!(storage.row_store().count("vectors", Some(&lsa_rows)).unwrap(), 0);
}
