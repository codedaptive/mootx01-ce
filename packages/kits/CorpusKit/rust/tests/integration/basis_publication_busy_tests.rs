use std::sync::{mpsc, Arc};

use corpus_kit::CorpusKitError;

use super::setup::{basis, query, Fixture, MODEL, NOW};

#[test]
fn basis_publication_busy_keeps_serving_basis() {
    let fixture = Fixture::new();
    fixture.add_documents();
    let vectors = Arc::clone(&fixture.vectors);
    let (holder_tx, holder_rx) = mpsc::channel();
    fixture.engine.set_before_reindex_publish(Some(Box::new(move || {
        let vectors = Arc::clone(&vectors);
        let (held_tx, held_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let holder = std::thread::spawn(move || {
            vectors.with_shadow_mutation_transaction(
                |_| {
                    held_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                    Ok(())
                },
                |error| error,
            )
        });
        held_rx.recv().expect("holder entered shadow transaction");
        holder_tx.send((release_tx, holder)).unwrap();
    })));

    let result = fixture.engine.reindex(NOW + 2);
    let (release, holder) = holder_rx.recv().expect("publish hook started holder");
    release.send(()).expect("release shadow transaction");
    holder.join().expect("holder thread").expect("shadow transaction");

    match result {
        Err(CorpusKitError::StoreUnavailable(message)) => assert_eq!(
            message, "reindex publish refused: the shadow mutation boundary stayed busy for 5 attempts"
        ),
        other => panic!("busy publication must return StoreUnavailable: {other:?}"),
    }
    assert_eq!(fixture.engine.publish_busy_refusals(), 5,
        "the publish commit makes 5 attempts in all, each refused busy");
    assert_eq!(basis(&fixture.storage), fixture.basis, "old basis remains persisted");
    assert_eq!(query(&fixture.engine), fixture.old, "old basis remains live");
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation,
        "old generation remains serving");
}
