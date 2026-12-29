// codechi:test zit
use super::support::IngestFixture;
use super::*;
use std::time::Duration;

#[test]
fn barrier_completes_while_a_drain_runs() {
    let fixture = IngestFixture::with_live_drainer("barrier-live-drain");
    for (text, source) in [
        ("rhodium iridium platinum group metal catalyst", "live-doc-1"),
        ("orchards grow apples and pears in autumn", "live-doc-2"),
    ] {
        fixture.corpus.enqueue_ingest(text, source, 1_700_000_000_000).expect("enqueue");
    }

    fixture.corpus.await_ingest_drain_within(Duration::from_secs(20)).expect("drain barrier");
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["done", "done"]);
    assert!(!fixture.corpus.recall("rhodium iridium platinum group metal catalyst", 5, 1_700_000_000_000)
        .expect("recall").is_empty());
}

#[test]
fn barrier_without_drain_progress_times_out_with_drain_timeout() {
    let fixture = IngestFixture::new("barrier-no-progress", false);
    for (text, source) in [("first pending document", "pending-1"), ("second pending document", "pending-2")] {
        fixture.corpus.enqueue_ingest(text, source, 1_700_000_000_000).expect("enqueue");
    }

    let error = fixture.corpus.await_ingest_drain_within(Duration::from_millis(200)).expect_err("drain timeout");
    assert!(matches!(error, CorpusKitError::DrainTimeout { pending: 2, in_flight: 0 }));
    assert_eq!(error.to_string(), "encode drain made no progress: 2 pending, 0 in flight");
}

#[test]
fn barrier_claims_nothing() {
    let fixture = IngestFixture::new("barrier-claims-nothing", false);
    for (text, source) in [("first untouched document", "untouched-1"), ("second untouched document", "untouched-2")] {
        fixture.corpus.enqueue_ingest(text, source, 1_700_000_000_000).expect("enqueue");
    }

    assert!(matches!(fixture.corpus.await_ingest_drain_within(Duration::from_millis(200)),
        Err(CorpusKitError::DrainTimeout { pending: 2, in_flight: 0 })));
    assert_eq!(fixture.corpus.ingest_queue_depth().expect("queue depth"), (2, 0));
    assert_eq!(fixture.chunk_count(), 0);
    assert_eq!(fixture.queue().in_flight_count_for_stream(&encode_stream_id()).expect("in-flight count"), 0);
}
