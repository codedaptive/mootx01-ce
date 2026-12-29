use std::time::Duration;

use genius_locus_kit::WriteMode;

use crate::encode_intake_support::{capture_frame, provision_glk_estate, NOW};

#[test]
fn held_foreground_gate_stops_background_drain_but_not_explicit_drain() {
    let (mut coord, handle) = provision_glk_estate();
    let corpus = coord.corpus_for(&handle).unwrap();
    let gate = coord.foreground_gate();
    let _held = gate.enter();
    let drawer = coord
        .capture_with_mode(
            &handle,
            capture_frame("quayside lantern seabirds"),
            NOW,
            WriteMode::Regular,
        )
        .unwrap();
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(corpus.ingest_queue_depth().unwrap(), (1, 0));
    assert!(corpus.bm25_top_k("quayside", 10).unwrap().is_empty());
    assert_eq!(corpus.drain_content_queue_once().unwrap(), 1);
    let hits = corpus.bm25_top_k("quayside", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0, drawer.id);
}
