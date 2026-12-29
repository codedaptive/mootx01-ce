#![cfg(feature = "persistencekit")]
// codechi:test rit
// in_flight_count.rs — the in-flight COUNT probes agree with the in-flight
// LISTING for a queue holding several streams and several statuses. Depth
// probes polled in a loop (the reindex backfill's backpressure wait) rely on
// the count to avoid decoding every in-flight row.
//
// Success criteria:
//   1. `in_flight_count` equals `in_flight().len()`;
//   2. `in_flight_count_for_stream` equals the listing filtered to the stream;
//   3. "new" and "done" jobs are never counted;
//   4. an unknown stream counts zero;
//   5. the QueueKit facade routes to the backend counts.

use crate::kit_job_support::{make_backend, make_job};
use queuekit::persistencekit::PersistenceKitBackend;
use queuekit::{ObservationStatus, QueueBackend, QueueKit, StreamId};

/// Stream "encode": 4 written then claimed, one completed, 2 more pending
/// (3 in flight). Stream "import": 2 claimed, 1 more pending (2 in flight).
fn mixed_queue() -> PersistenceKitBackend {
    let backend = make_backend();
    let mut seq = 0u64;
    let mut next = || {
        seq += 1;
        seq
    };
    for _ in 0..4 {
        backend.write(&make_job(next(), "encode")).unwrap();
    }
    for _ in 0..2 {
        backend.write(&make_job(next(), "import")).unwrap();
    }
    let claimed = backend.drain_available(100_000).unwrap();
    let first_encode = claimed
        .iter()
        .find(|(j, _)| j.stream_id.0 == "encode")
        .map(|(j, _)| j.id.clone())
        .unwrap();
    backend
        .complete(&first_encode, ObservationStatus::Done, Vec::new())
        .unwrap();
    for _ in 0..2 {
        backend.write(&make_job(next(), "encode")).unwrap();
    }
    backend.write(&make_job(next(), "import")).unwrap();
    backend
}

#[test]
fn counts_equal_listing_for_mixed_status_mixed_stream_queue() {
    let backend = mixed_queue();
    let listed = backend.in_flight().unwrap();
    assert_eq!(listed.len(), 5);
    assert_eq!(backend.in_flight_count().unwrap(), listed.len());
    for name in ["encode", "import"] {
        let stream = StreamId(name.to_string());
        let expected = listed.iter().filter(|j| j.stream_id == stream).count();
        assert_eq!(backend.in_flight_count_for_stream(&stream).unwrap(), expected);
    }
    assert_eq!(
        backend
            .in_flight_count_for_stream(&StreamId("encode".to_string()))
            .unwrap(),
        3
    );
    assert_eq!(
        backend
            .in_flight_count_for_stream(&StreamId("import".to_string()))
            .unwrap(),
        2
    );
}

#[test]
fn unknown_stream_counts_zero() {
    let backend = mixed_queue();
    assert_eq!(
        backend
            .in_flight_count_for_stream(&StreamId("dreaming".to_string()))
            .unwrap(),
        0
    );
}

#[test]
fn facade_routes_to_backend_counts() {
    let queue = QueueKit::new(mixed_queue());
    assert_eq!(queue.in_flight_count().unwrap(), 5);
    assert_eq!(
        queue
            .in_flight_count_for_stream(&StreamId("encode".to_string()))
            .unwrap(),
        3
    );
}
