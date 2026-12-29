use std::sync::Arc;

use corpus_kit::{BasisStore, CorpusContentStore, CorpusDocumentStore, CorpusIndexStateStore};
use corpus_kit::content::content_digest_bytes;
use corpus_kit::provider_coverage_store::CorpusProviderCoverageStore;
use super::setup::{open_engine, Fixture, MODEL, NOW};
use super::setup::{open_attached_both, open_both, LSA, VERSION};

#[test]
fn settle_writes_records_ingested_into_an_abandoned_shadow() {
    let fixture = Fixture::new();
    let bases = BasisStore::new(Arc::clone(&fixture.storage));
    let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
    let coverage = CorpusProviderCoverageStore::new(Arc::clone(&fixture.storage));
    let both = open_both(&fixture.storage);
    both.reindex(NOW + 1).unwrap();
    drop(both);
    for i in 0..48 {
        documents.put(&format!("orchard river forest unique{i}"), &format!("extra-{i}"), NOW + 2).unwrap();
    }
    fixture.engine.reindex(NOW + 3).unwrap();
    let stable = bases.load(MODEL, VERSION).unwrap().unwrap();
    let stable_digest = content_digest_bytes(&stable.basis);
    assert_eq!(stable.trained_chunk_count, 51);
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), Some(3));

    let stable_only = open_engine(&fixture.storage);
    stable_only.arm_reindex_kill_before_publish();
    stable_only.reindex(NOW + 4).unwrap();
    assert!(fixture.vectors.building_shadow_generations().unwrap().contains_key(MODEL));
    documents.put("harbour ferry lantern orchard meadow", "shadow-record", NOW + 5).unwrap();
    // The stable-only engine cannot settle the grown young LSA slot during this ingest.
    assert!(stable_only.index_content("shadow-record", NOW + 6).unwrap());
    assert!(fixture.vectors.building_shadow_generations().unwrap().contains_key(MODEL));
    assert_eq!(coverage.coverage_for("shadow-record").unwrap().get(MODEL), Some(&stable_digest));
    assert!(!fixture.vectors.vectors_for_item_ids(&["shadow-record".into()], MODEL, 0).unwrap().contains_key("shadow-record"));
    drop(stable_only);

    let both = open_both(&fixture.storage);
    assert!(both.index_content("a", NOW + 7).unwrap());
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), Some(52));
    assert_eq!(content_digest_bytes(&bases.load(MODEL, VERSION).unwrap().unwrap().basis), stable_digest);
    assert!(fixture.vectors.building_shadow_generations().unwrap().is_empty());
    assert!(fixture.vectors.vectors_for_item_ids(&["shadow-record".into()], MODEL, 0).unwrap().contains_key("shadow-record"),
        "settle must preserve the stable-slot vector ingested into the abandoned shadow");
}

#[test]
fn settle_writes_unselected_slot_missing_its_vector() {
    let fixture = Fixture::new();
    let bases = BasisStore::new(Arc::clone(&fixture.storage));
    let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
    let coverage = CorpusProviderCoverageStore::new(Arc::clone(&fixture.storage));
    let both = open_both(&fixture.storage);
    both.reindex(NOW + 1).unwrap();
    drop(both);
    for i in 0..48 {
        documents.put(&format!("orchard river forest unique{i}"), &format!("extra-{i}"), NOW + 2).unwrap();
    }
    fixture.engine.reindex(NOW + 3).unwrap();
    let stable = bases.load(MODEL, VERSION).unwrap().unwrap();
    let stable_digest = content_digest_bytes(&stable.basis);
    let stable_generation = fixture.vectors.serving_generation(MODEL).unwrap();
    let young_generation = fixture.vectors.serving_generation(LSA).unwrap();
    assert_eq!(stable.trained_chunk_count, 51);
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), Some(3));

    let record = documents.put("harbour ferry lantern orchard meadow", "structural", NOW + 4).unwrap();
    let attached = open_attached_both(&fixture.storage);
    assert_eq!(attached.index_content_structural_batch(&["structural".into()], NOW + 5).unwrap(), 1);
    drop(attached);
    let checkpoint = CorpusIndexStateStore::new(Arc::clone(&fixture.storage)).state("structural").unwrap().unwrap();
    assert_eq!(checkpoint.revision, record.revision);
    assert!(!coverage.coverage_for("structural").unwrap().contains_key(MODEL));
    assert!(!fixture.vectors.vectors_for_item_ids(&["structural".into()], MODEL, 0).unwrap().contains_key("structural"));

    let both = open_both(&fixture.storage);
    documents.put("silver orchard blossoms garden meadow sunshine petals birds", "trigger", NOW + 6).unwrap();
    assert!(both.index_content("trigger", NOW + 7).unwrap());
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), Some(53));
    assert!(fixture.vectors.serving_generation(LSA).unwrap() > young_generation);
    assert_eq!(content_digest_bytes(&bases.load(MODEL, VERSION).unwrap().unwrap().basis), stable_digest);
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), stable_generation);
    assert!(fixture.vectors.vectors_for_item_ids(&["structural".into()], MODEL, 0).unwrap().contains_key("structural"),
        "settle must write the missing stable-slot vector");
    assert_eq!(coverage.coverage_for("structural").unwrap().get(MODEL), Some(&stable_digest));
}

#[test]
fn settle_skips_covered_unselected_slot() {
    use corpus_kit::CorpusContentSource;
    use persistence_kit::{Column, StoragePredicate, TypedValue};

    let fixture = Fixture::new();
    let bases = BasisStore::new(Arc::clone(&fixture.storage));
    let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
    let coverage = CorpusProviderCoverageStore::new(Arc::clone(&fixture.storage));
    let both = open_both(&fixture.storage);
    both.reindex(NOW + 1).unwrap();
    drop(both);
    for i in 0..48 {
        documents.put(&format!("orchard river forest unique{i}"), &format!("extra-{i}"), NOW + 2).unwrap();
    }
    fixture.engine.reindex(NOW + 3).unwrap();
    let stable_digest = content_digest_bytes(&bases.load(MODEL, VERSION).unwrap().unwrap().basis);
    let young_generation = fixture.vectors.serving_generation(LSA).unwrap();
    let index = CorpusIndexStateStore::new(Arc::clone(&fixture.storage));
    let record = documents.record("a").unwrap().unwrap();
    let checkpoint = index.state("a").unwrap().unwrap();
    assert_eq!(checkpoint.revision, record.revision);
    assert_eq!(checkpoint.digest, record.digest);
    assert_eq!(coverage.coverage_for("a").unwrap().get(MODEL), Some(&stable_digest));
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), Some(3));
    let vector = fixture.vectors.vectors_for_item_ids(&["a".into()], MODEL, 0).unwrap().remove("a").unwrap().bytes;
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("corpus_provider_coverage", "content_id"), TypedValue::Text("a".into())),
        StoragePredicate::Eq(Column::new("corpus_provider_coverage", "model_id"), TypedValue::Text(MODEL.into())),
    ]);
    let coverage_time = || {
        let rows = fixture.storage.row_store().query("corpus_provider_coverage", Some(&predicate), &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        rows[0].get("updated_at").cloned().unwrap()
    };
    assert_eq!(coverage_time(), TypedValue::Timestamp(NOW + 3));

    let both = open_both(&fixture.storage);
    documents.put("silver orchard blossoms garden meadow sunshine petals birds", "trigger", NOW + 4).unwrap();
    assert!(both.index_content("trigger", NOW + 5).unwrap());
    assert_eq!(bases.trained_chunk_count(LSA, VERSION).unwrap(), Some(52));
    assert!(fixture.vectors.serving_generation(LSA).unwrap() > young_generation);
    assert_eq!(coverage.coverage_for("a").unwrap().get(MODEL), Some(&stable_digest));
    assert_eq!(coverage_time(), TypedValue::Timestamp(NOW + 3), "covered stable slot must not be rewritten");
    assert_eq!(fixture.vectors.vectors_for_item_ids(&["a".into()], MODEL, 0).unwrap().remove("a").unwrap().bytes, vector);
    // random-indexing-v1 has no registered coverage-bit offset.
}
