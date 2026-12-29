// A duty drain yields to a foreground call: while a foreground ticket is held
// the drain claims nothing and the job stays pending; once it drops, the next
// drain pays the job.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use crate::blocking_span_encoder::BlockingSpanEncoder;
use crate::span_encoder_lane_support::{capture_drawer, EstateStores, ScriptedSpanEncoder, NOW};

#[test]
fn duty_yields_to_foreground_until_the_ticket_drops() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    coord.install_span_encoder_for_testing(&handle, Arc::new(ScriptedSpanEncoder::live()));
    capture_drawer(&coord, &handle);
    let kind = DutyKind::SpanEncode;
    let owed = coord.duty_debt_at(&handle, kind, NOW).expect("debt");
    assert!(coord.enqueue_duty(&handle, kind, NOW).expect("enqueue"));

    let ticket = coord.foreground_gate().enter();
    let yielded = coord.drain_duty(&handle, kind, NOW).expect("drain under the gate");
    drop(ticket);
    let paid = coord.drain_duty(&handle, kind, NOW).expect("drain after the gate");

    let rows: [(&str, bool); 3] = [
        ("the debt is owed", owed > 0),
        ("the gated drain claims and pays nothing", (yielded.jobs_run, yielded.units_paid, yielded.remaining_debt, yielded.lease_held)
            == (0, 0, owed, false)),
        ("the pending job is paid after the ticket drops", paid.jobs_run == 1 && paid.units_paid > 0),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
    coord.close(&handle).expect("close");
}

#[test]
fn resident_span_encode_yields_before_its_write() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    let store = coord.vector_store_for(&handle).expect("vector store");
    let calls = Arc::new(AtomicUsize::new(0));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let encoder = BlockingSpanEncoder::new(Arc::clone(&calls), Some((entered_tx, release_rx)));

    for index in 0..5 {
        let content = format!("{index} {}", "alpha ".repeat(989));
        let frame = CaptureFrame::new(
            &content,
            CaptureChannel::Typed,
            "span-encoder-lane",
            LatticeAnchor::udc("000"),
            "span-encoder-lane",
            "test-v1",
        );
        coord.capture(&handle, frame, NOW).expect("capture");
    }
    assert_eq!(coord.estate_for(&handle).unwrap().count_span_index_debt().unwrap(), 5);

    let gate = coord.foreground_gate();
    let worker_handle = handle.clone();
    let worker_store = Arc::clone(&store);
    let worker = thread::spawn(move || {
        let paid = coord.run_span_encode_batch_with(&worker_handle, Some(&encoder), &worker_store, 5, NOW)
            .expect("span cycle");
        (coord, encoder, paid)
    });
    entered_rx.recv().expect("first encode entered");
    let ticket = gate.enter();
    release_tx.send(()).expect("release encoder");
    let (mut coord, encoder, paid) = worker.join().expect("span worker");

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(paid, 0);
    assert_eq!(coord.estate_for(&handle).unwrap().count_span_index_debt().unwrap(), 5);
    drop(ticket);
    assert_eq!(coord.run_span_encode_batch_with(&handle, Some(&encoder), &store, 5, NOW).unwrap(), 5);
    assert_eq!(calls.load(Ordering::SeqCst), 6);
    assert_eq!(coord.estate_for(&handle).unwrap().count_span_index_debt().unwrap(), 0);
    coord.close(&handle).expect("close");
}

#[test]
fn drain_span_encode_give_way_sends_fresh_job() {
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
    use persistence_kit::inmemory::InMemoryStorage;
    use persistence_kit::Storage;
    use queuekit::QueueBackend;

    let scratch = crate::scratch::ScratchDir::new("span-drain-give-way");
    let (mut coord, handle, storage) = crate::duty_stream_support::open(&scratch.file("estate.sqlite"));
    coord.provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID).unwrap();
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    EstateFormatStore::new(Arc::clone(&backing)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    coord.wire_glk_substores(&handle, backing, corpus_kit_providers::default_ensemble(), NOW).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    coord.install_span_encoder_for_testing(&handle, Arc::new(BlockingSpanEncoder::new(
        Arc::clone(&calls), Some((entered_tx, release_rx)),
    )));
    for _ in 0..5 { capture_drawer(&coord, &handle); }
    let kind = DutyKind::SpanEncode;
    let owed = coord.estate_for(&handle).unwrap().count_span_index_debt().unwrap();
    assert_eq!(owed, 5);
    assert!(coord.enqueue_duty(&handle, kind, NOW).unwrap());
    let gate = coord.foreground_gate();
    let worker_handle = handle.clone();
    let worker = thread::spawn(move || {
        let report = coord.drain_duty(&worker_handle, kind, NOW).unwrap();
        (coord, report)
    });
    entered_rx.recv().unwrap();
    let ticket = gate.enter();
    release_tx.send(()).unwrap();
    let (mut coord, report) = worker.join().unwrap();
    assert_eq!((report.jobs_run, report.units_paid), (1, 0));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(coord.estate_for(&handle).unwrap().count_span_index_debt().unwrap(), owed);
    let (queue, _) = crate::duty_stream_support::queue(storage.as_ref());
    assert_eq!(queue.pending_count_for_stream(&kind.stream_id()).unwrap(), 1);
    drop(ticket);
    let paid = coord.drain_duty(&handle, kind, NOW + 60_000).unwrap();
    assert!(paid.units_paid > 0);
    assert_eq!(coord.estate_for(&handle).unwrap().count_span_index_debt().unwrap(), 0);
}
