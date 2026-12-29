use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use corpus_kit::{Corpus, EmbeddingModelConfig};
use queuekit::DrainLease;

use crate::claim_gate_stand_in::ClaimGateStandIn;
use crate::sqlite_storage::sqlite;

#[test]
fn a_closed_corpus_takes_neither_lease() {
    let scratch = crate::scratch::ScratchDir::new("corpus-closed-gate");
    let path = scratch.file("estate.sqlite");
    let dir = Path::new(&path).parent().unwrap();
    let encode = DrainLease::new(dir, "encode", "probe-owner".into());
    let import = DrainLease::new(dir, "import", "probe-owner".into());
    let gate = Arc::new(ClaimGateStandIn::with_sampler(Box::new(move || {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        let encode_held = encode.is_held_by_other(now);
        let import_held = import.is_held_by_other(now);
        encode_held || import_held
    })));
    let corpus = Arc::new(Corpus::open(sqlite(&path), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    corpus.mount_ingest_queue().unwrap();
    gate.wait_for_asks(6, Duration::from_secs(30));
    let samples = gate.samples();
    corpus.drop_ingest_queue();
    assert!(samples.len() >= 6);
    assert!(samples.iter().all(|held| !held), "neither lease may be held on any refused pass");
}

#[test]
fn a_corpus_holder_releases_both_leases_when_its_gate_closes() {
    let scratch = crate::scratch::ScratchDir::new("corpus-closing-gate");
    let path = scratch.file("estate.sqlite");
    let gate = Arc::new(ClaimGateStandIn::open_from_start());
    let corpus = Arc::new(Corpus::open(sqlite(&path), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    let dir = Path::new(&path).parent().unwrap();
    let encode = DrainLease::new(dir, "encode", "probe-owner".into());
    let import = DrainLease::new(dir, "import", "probe-owner".into());
    let held = || {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        (encode.is_held_by_other(now), import.is_held_by_other(now))
    };

    corpus.mount_ingest_queue().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut acquired = held();
    for _ in 0..200 {
        if acquired == (true, true) || Instant::now() >= deadline { break; }
        let next = gate.asks() + 1;
        gate.wait_for_asks(next, deadline.saturating_duration_since(Instant::now()));
        acquired = held();
    }
    assert_eq!(acquired, (true, true), "both streams must hold their leases before closing the gate");

    gate.close();
    let release_deadline = Instant::now() + Duration::from_secs(5);
    let mut remaining = held();
    while remaining != (false, false) && Instant::now() < release_deadline {
        std::thread::sleep(Duration::from_millis(10));
        remaining = held();
    }
    corpus.drop_ingest_queue();
    assert_eq!(remaining, (false, false), "both streams must release on a refused pass");
}
