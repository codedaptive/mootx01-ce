use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_queue::{DutyClaim, DutyKind};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use queuekit::QueueBackend;

use crate::duty_stream_support::{open, queue, NOW};
use crate::scratch::ScratchDir;

#[test]
fn root_rebuild_before_landed() {
    let scratch = ScratchDir::new("root-before-landed");
    let path = scratch.file("estate.sqlite");
    let (mut coord, handle, storage) = open(&path);
    coord.estate_for(&handle).unwrap().set_meta("merkle_rollup_pending", "1").unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    coord.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], NOW).unwrap();
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, NOW).unwrap());
    coord.close(&handle).unwrap();
    drop(storage);
    drop(coord);

    let (mut coord, handle, storage) = open(&path);
    let work = match coord.claim_duty(&handle, DutyKind::RootRebuild, NOW + 60_000).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected queued root-rebuild work"),
    };
    let gate = coord.foreground_gate();
    let ticket = gate.enter();
    let output = work.run(&gate);
    let report = coord.commit_duty(&handle, output, NOW + 60_000).unwrap();
    assert_eq!((report.jobs_run, report.units_paid), (1, 0));
    let (queue, _) = queue(storage.as_ref());
    assert_eq!(queue.pending_count_for_stream(&DutyKind::RootRebuild.stream_id()).unwrap(), 0);
    drop(ticket);
}
