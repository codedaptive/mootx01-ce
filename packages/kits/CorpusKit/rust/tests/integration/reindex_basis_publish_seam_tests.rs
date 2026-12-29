use std::sync::Arc;

use corpus_kit::{BasisStore, CorpusDocumentStore, CorpusKitError};

use super::setup::{basis, open_engine, query, Fixture, MODEL, NOW};

#[test]
fn killed_settle_keeps_old_basis_serving() {
    let mut failed = Vec::new();
    for (name, train_fault) in [
        ("train fault after the training commit", true),
        ("kill before publish", false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let fixture = Fixture::new();
            let trained = BasisStore::new(Arc::clone(&fixture.storage))
                .trained_chunk_count(MODEL, "1.1.0").unwrap().unwrap();
            assert_eq!(trained, 3, "{name}: trained on three documents");
            assert!(trained < 50, "{name}: basis is young");
            assert_eq!(fixture.engine.count().unwrap(), 3, "{name}: initial indexed count");
            corpus_kit::CorpusContentStore::put(
                &CorpusDocumentStore::new(Arc::clone(&fixture.storage)),
                "harbour ferry lantern galaxy planet astronomy telescope stars", "d", NOW + 1,
            ).expect("put new document");
            if train_fault {
                fixture.engine.arm_train_fault_after(Some(MODEL));
            } else {
                fixture.engine.arm_reindex_kill_before_publish();
            }
            let result = fixture.engine.index_content("d", NOW + 2);
            if train_fault {
                assert!(matches!(result, Err(CorpusKitError::InvalidConfiguration(ref message))
                    if message.contains("injected training fault after commit")),
                    "{name}: expected injected training fault, got {result:?}");
            } else {
                result.expect("a killed settle returns Ok without publishing");
                assert!(fixture.vectors.building_shadow_generations().unwrap().contains_key(MODEL),
                    "precondition: kill left the shadow building");
                assert_ne!(query(&fixture.engine), fixture.old,
                    "precondition: the killed settle built a different query basis");
            }
            assert_eq!(fixture.engine.count().unwrap(), 4, "{name}: indexed count exceeds trained count");
            let reopened = open_engine(&fixture.storage);
            assert_eq!(basis(&fixture.storage), fixture.basis, "{name}: persisted basis");
            assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), 1, "{name}: serving generation");
            assert_eq!(query(&reopened), fixture.old, "{name}: reopened query basis");
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn killed_retrain_keeps_old_basis_serving() {
    let fixture = Fixture::new();
    fixture.add_documents();
    fixture.engine.arm_reindex_kill_before_publish();
    fixture.engine.reindex(NOW + 2).expect("a killed reindex returns Ok without publishing");
    let new = query(&fixture.engine);
    assert_ne!(new, fixture.old, "precondition: the killed retrain built a different query basis");
    assert!(fixture.vectors.building_shadow_generations().unwrap().contains_key(MODEL),
        "precondition: kill left the shadow building");
    drop(fixture.engine);
    let reopened = open_engine(&fixture.storage);
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation,
        "the old generation remains serving");
    assert_eq!(basis(&fixture.storage), fixture.basis, "the old basis remains persisted");
    assert_eq!(query(&reopened), fixture.old, "reopened queries use the old generation's basis");
}

#[test]
fn killed_retrain_leaves_resumed_shadow_building() {
    let fixture = Fixture::new();
    let shadow = fixture.vectors.begin_shadow_generation(&[MODEL])
        .expect("begin interrupted shadow")[MODEL];
    fixture.add_documents();
    fixture.engine.arm_reindex_kill_before_publish();
    fixture.engine.reindex(NOW + 2).expect("a killed reindex returns Ok without publishing");
    assert_eq!(fixture.vectors.building_shadow_generations().unwrap().get(MODEL), Some(&shadow),
        "the resumed shadow remains building at its original generation");
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation,
        "the old generation remains serving");
    assert_eq!(basis(&fixture.storage), fixture.basis, "the old basis remains persisted");
}

#[test]
fn publish_refuses_when_shadow_no_longer_building() {
    let fixture = Fixture::new();
    fixture.add_documents();
    let vectors = Arc::clone(&fixture.vectors);
    fixture.engine.set_before_reindex_publish(Some(Box::new(move || {
        vectors.abandon_shadow_generation(&[MODEL]).expect("abandon building shadow");
    })));
    match fixture.engine.reindex(NOW + 2) {
        Err(corpus_kit::CorpusKitError::StoreUnavailable(message)) => assert_eq!(
            message,
            "reindex publish refused: random-indexing-v1 no longer holds its building shadow",
            "publish must report the lost shadow"
        ),
        other => panic!("publishing an abandoned shadow must refuse as StoreUnavailable: {other:?}"),
    }
    assert_eq!(basis(&fixture.storage), fixture.basis, "failed publish retains the old basis");
    assert_eq!(query(&fixture.engine), fixture.old, "failed publish restores the live basis");
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation,
        "failed publish retains the old generation");
}
