// codechi:test rit
#[cfg(feature = "persistencekit")]
use queuekit::{ObservationStatus, QueueBackend, StreamId};

#[cfg(feature = "persistencekit")]
mod pk {
    use crate::kit_job_support::{make_backend, make_job};
    use super::*;

    /// reclaim_in_flight_for_stream returns the exact count of cur rows reset.
    #[test]
    fn reclaim_count_accurate() {
        let backend = make_backend();
        let encode = StreamId("encode".to_string());
        let dreaming = StreamId("dreaming".to_string());

        // Write two encode jobs and one dreaming job; drain all to cur.
        backend.write(&make_job(1, "encode")).unwrap();
        backend.write(&make_job(2, "encode")).unwrap();
        backend.write(&make_job(3, "dreaming")).unwrap();
        let claimed = backend.drain_available(100_000).unwrap();
        assert_eq!(claimed.len(), 3, "all three jobs should be claimed");

        // Reclaim only the encode stream.
        let n = backend.reclaim_in_flight_for_stream(&encode).unwrap();
        assert_eq!(n, 2, "must reclaim exactly 2 encode cur rows");

        // Dreaming row is still cur — not pending.
        let dreaming_pending = backend.pending_count_for_stream(&dreaming).unwrap();
        assert_eq!(dreaming_pending, 0, "dreaming cur row must not be reset");
    }

    // ── 2. State after reclaim: rows become new and are re-claimable ─────────

    #[test]
    fn reclaimed_rows_are_new_and_claimable() {
        let backend = make_backend();
        let encode = StreamId("encode".to_string());

        let j = make_job(1, "encode");
        let j_id = j.id.clone();
        backend.write(&j).unwrap();
        backend.drain_available(100_000).unwrap();   // → cur

        // No pending rows before reclaim.
        assert_eq!(backend.pending_count_for_stream(&encode).unwrap(), 0);

        backend.reclaim_in_flight_for_stream(&encode).unwrap();

        // After reclaim: the row is back in "new".
        assert_eq!(backend.pending_count_for_stream(&encode).unwrap(), 1);

        // drain_available_for_stream picks it up again.
        let reclaimed = backend.drain_available_for_stream(&encode, 100_000).unwrap();
        assert_eq!(reclaimed.len(), 1);
        assert_eq!(reclaimed[0].0.id, j_id);
    }

    // ── 3. Stream isolation ───────────────────────────────────────────────────

    #[test]
    fn stream_isolation() {
        let backend = make_backend();
        let encode = StreamId("encode".to_string());
        let dreaming = StreamId("dreaming".to_string());

        backend.write(&make_job(1, "encode")).unwrap();
        backend.write(&make_job(2, "dreaming")).unwrap();
        backend.drain_available(100_000).unwrap();   // both → cur

        // Reclaim only encode.
        let n = backend.reclaim_in_flight_for_stream(&encode).unwrap();
        assert_eq!(n, 1);

        // Dreaming row is still cur — pending count is zero.
        assert_eq!(backend.pending_count_for_stream(&dreaming).unwrap(), 0);

        // In-flight count is exactly one (the dreaming row).
        let in_flight = backend.in_flight().unwrap();
        assert_eq!(in_flight.len(), 1);
        assert_eq!(in_flight[0].stream_id, dreaming);
    }

    // ── 4. Empty queue returns 0 ─────────────────────────────────────────────

    #[test]
    fn empty_queue_returns_zero() {
        let backend = make_backend();
        let encode = StreamId("encode".to_string());
        let n = backend.reclaim_in_flight_for_stream(&encode).unwrap();
        assert_eq!(n, 0);
    }

    // ── 5. Done rows are NOT reset ───────────────────────────────────────────

    #[test]
    fn done_rows_untouched() {
        let backend = make_backend();
        let encode = StreamId("encode".to_string());

        let j = make_job(1, "encode");
        let j_id = j.id.clone();
        backend.write(&j).unwrap();
        let claimed = backend.drain_available(100_000).unwrap();
        let (claimed_job, _) = &claimed[0];
        // Complete via the QueueBackend trait's complete().
        backend
            .complete(&claimed_job.id, ObservationStatus::Done, vec![])
            .unwrap();

        // reclaim_in_flight must not touch done rows.
        let n = backend.reclaim_in_flight_for_stream(&encode).unwrap();
        assert_eq!(n, 0);

        // Done row is still done.
        let done = backend.completed(None).unwrap();
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].id, j_id);
    }
}

#[cfg(feature = "persistencekit")]
mod facade_tests {
    use crate::kit_job_support::{make_job, make_kit};
    use super::StreamId;

    fn now_secs() -> f64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    }

    /// Facade delegates to PersistenceKitBackend and returns the correct count.
    #[test]
    fn facade_delegates_correctly() {
        let kit = make_kit();
        let encode = StreamId("encode".to_string());

        // Write two encode jobs; drain them to cur via the facade.
        kit.send(&make_job(1, "encode")).unwrap();
        kit.send(&make_job(2, "encode")).unwrap();
        kit.drain_for_stream(&encode, 100_000, now_secs()).unwrap();

        let n = kit.reclaim_in_flight_for_stream(&encode).unwrap();
        assert_eq!(n, 2);
    }

}
