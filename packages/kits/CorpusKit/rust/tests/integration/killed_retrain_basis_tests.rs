use super::setup::{basis, open_engine, query, Fixture, MODEL, NOW};

#[test]
fn aborted_reindex_restores_serving_basis() {
    let fixture = Fixture::new();
    fixture.add_documents();
    fixture.engine.arm_train_fault_after(Some(MODEL));
    match fixture.engine.reindex(NOW + 2) {
        Err(corpus_kit::CorpusKitError::InvalidConfiguration(message)) => assert!(
            message.contains("injected training fault after commit"),
            "reindex must abort with the armed fault: {message}"
        ),
        other => panic!("fault after training must abort reindex with the armed fault: {other:?}"),
    }
    assert_eq!(query(&fixture.engine), fixture.old, "aborted reindex must restore the live basis");
    assert_eq!(basis(&fixture.storage), fixture.basis, "aborted reindex must retain the persisted basis");
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation);
    drop(fixture.engine);
    let reopened = open_engine(&fixture.storage);
    assert_eq!(query(&reopened), fixture.old, "reopened engine must use the old basis");
}

#[test]
fn completed_reindex_publishes_basis_with_generation() {
    let fixture = Fixture::new();
    fixture.add_documents();
    fixture.engine.reindex(NOW + 2).expect("publish second generation");
    let new = query(&fixture.engine);
    assert_ne!(new, fixture.old, "precondition: retraining changes the query vector");
    assert_ne!(basis(&fixture.storage), fixture.basis, "precondition: retraining changes the basis");
    assert!(fixture.vectors.serving_generation(MODEL).unwrap() > fixture.generation,
        "successful reindex advances the serving generation");
    let digest = corpus_kit::content::content_digest_bytes(&basis(&fixture.storage));
    assert_eq!(fixture.engine.provider_generations(), vec![(MODEL.to_string(), digest)],
        "the serving provider and persisted basis have the same digest");
    drop(fixture.engine);
    let reopened = open_engine(&fixture.storage);
    assert_eq!(query(&reopened), new, "reopen uses the published basis");
}
