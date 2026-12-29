// codechi:test zit
//! Recall queue contract; the storage and queue are real in-memory implementations.
mod support;
use support::{fixture, queue, request, AFTER, BEFORE, NOW};
use genius_locus_kit::recall::RecallOrigin;
use locus_kit::drawer_store::DrawerStore;

#[test]
fn recall_queues_trace_job_before_reply() {
    let (coord, handle, store) = fixture();
    let result = coord.recall_scored(&handle, request(RecallOrigin::External), NOW).unwrap();
    assert_eq!(result.hits.len(), 1);
    assert_eq!(store.count_recall_traces().unwrap(), 0);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 1);
    assert_eq!(coord.dreaming_queue_pending_count(&handle), Some(0));
    let rows = coord.recent_recall_traces(&handle, BEFORE, AFTER).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].target, result.hits[0].id);
    assert_eq!(rows[0].recalled_at, "2024-03-05T06:26:40.250Z");
    assert_eq!(rows[0].score, Some(f64::from(result.hits[0].score.final_score)));
    assert_eq!(rows[0].operational_bitmap, 0);
    assert_eq!(rows[0].door.as_deref(), Some("test-door"));
    assert_eq!(rows[0].composition.as_deref(), Some("test-composition"));
    assert_eq!(rows[0].lane_ranks.as_deref(), Some("{\"locus\":1}"));
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 0);
}

#[test]
fn recall_internal_does_not_queue_trace() {
    let (coord, handle, store) = fixture();
    assert_eq!(coord.recall_scored(&handle, request(RecallOrigin::Internal), NOW).unwrap().hits.len(), 1);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 0);
    assert_eq!(store.count_recall_traces().unwrap(), 0);
}

#[test]
fn recall_flags_failed_trace_enqueue() {
    let (coord, handle, _) = fixture();
    let normal = coord.recall_scored(&handle, request(RecallOrigin::External), NOW).unwrap();
    coord.inject_recall_trace_enqueue_error("injected");
    let failed = coord.recall_scored(&handle, request(RecallOrigin::External), NOW).unwrap();
    assert!(!normal.degraded_stages.iter().any(|s| s == "recall.trace_write_failed"));
    assert!(failed.degraded_stages.iter().any(|s| s == "recall.trace_write_failed"));
    assert_eq!(normal.hits.iter().map(|h| &h.id).collect::<Vec<_>>(),
               failed.hits.iter().map(|h| &h.id).collect::<Vec<_>>());
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 1);
}

#[test]
fn readers_drain_trace_stream_first() {
    use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
    for reader in ["mark", "tournament", "prune", "recent", "count", "consolidation"] {
        let (coord, handle, store) = fixture();
        let hit = coord.recall_scored(&handle, request(RecallOrigin::External), NOW).unwrap();
        assert_eq!(hit.hits.len(), 1, "{reader}");
        assert_eq!(coord.pending_recall_trace_jobs(&handle), 1, "{reader}");
        match reader {
            "mark" => assert_eq!(coord.mark_recall_used(&handle, &hit.hits[0].id, BEFORE, AFTER).unwrap(), 1),
            "tournament" => {
                EstateFormatStore::new(coord.migration_storage(&handle).unwrap()).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
                coord.end_of_day_tournament(&handle, NOW).unwrap();
            },
            "prune" => assert_eq!(coord.prune_recall_traces(&handle, AFTER).unwrap(), 1),
            "recent" => assert_eq!(coord.recent_recall_traces(&handle, BEFORE, AFTER).unwrap().len(), 1),
            "count" => assert_eq!(coord.count_recall_traces(&handle).unwrap(), 1),
            "consolidation" => { coord.consolidation_sweep_report(&handle, NOW, &ConsolidationConfig::default(), None).unwrap(); },
            _ => unreachable!(),
        }
        assert_eq!(coord.pending_recall_trace_jobs(&handle), 0, "{reader}");
        assert_eq!(store.count_recall_traces().unwrap(), if reader == "prune" { 0 } else { 1 }, "{reader}");
    }
}

#[test]
fn write_queued_recall_traces_batches_and_yields() {
    let (coord, handle, store) = fixture();
    queue(&coord, &handle, 9);
    let ticket = coord.foreground_gate().enter();
    let held = coord.write_queued_recall_traces(&handle, NOW).unwrap();
    assert!(held.gave_way);
    assert_eq!(held.jobs_written, 0);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 9);
    drop(ticket);
    let written = coord.write_queued_recall_traces(&handle, NOW).unwrap();
    assert_eq!((written.transactions, written.jobs_written, written.rows_written), (2, 9, 9));
    assert_eq!(store.count_recall_traces().unwrap(), 9);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 0);
}

#[test]
fn write_queued_recall_traces_replays_after_ack_loss() {
    let (coord, handle, store) = fixture();
    queue(&coord, &handle, 1);
    coord.inject_recall_trace_ack_loss();
    coord.write_queued_recall_traces(&handle, NOW).unwrap();
    assert_eq!(store.count_recall_traces().unwrap(), 1);
    coord.write_queued_recall_traces(&handle, NOW + 31_000).unwrap();
    assert_eq!(store.count_recall_traces().unwrap(), 1);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 0);
}

#[test]
fn write_queued_recall_traces_backs_off_and_recovers() {
    let (coord, handle, store) = fixture();
    queue(&coord, &handle, 1);
    coord.inject_recall_trace_insert_error(Some("injected".into()), None);
    let failed = coord.write_queued_recall_traces(&handle, NOW).unwrap();
    assert_eq!(failed.jobs_written, 0);
    assert_eq!(failed.jobs_held, 1);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 1);
    assert!(coord.write_queued_recall_traces(&handle, NOW + 10_000).unwrap().deferred);
    let deferred = coord.write_queued_recall_traces(&handle, NOW + 59_000).unwrap();
    assert!(deferred.deferred);
    assert_eq!(deferred.transactions, 0);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 1);
    let ticket = coord.foreground_gate().enter();
    assert!(coord.write_queued_recall_traces(&handle, NOW + 61_000).unwrap().gave_way);
    drop(ticket);
    coord.inject_recall_trace_insert_error(None, None);
    let recovered = coord.write_queued_recall_traces(&handle, NOW + 61_000).unwrap();
    assert!(!recovered.deferred);
    assert_eq!(recovered.jobs_written, 1);
    assert_eq!(store.count_recall_traces().unwrap(), 1);
    assert!(!coord.write_queued_recall_traces(&handle, NOW + 31_001).unwrap().deferred);
}

#[test]
fn write_queued_recall_traces_holds_only_the_failing_recall() {
    let (coord, handle, store) = fixture();
    for offset in 0..8 {
        assert_eq!(coord.recall_scored(&handle, request(RecallOrigin::External), NOW + offset).unwrap().hits.len(), 1);
    }
    coord.inject_recall_trace_insert_error(Some("injected".into()), Some(NOW + 3));
    let report = coord.write_queued_recall_traces(&handle, NOW + 8).unwrap();
    assert_eq!((report.jobs_written, report.jobs_held, report.rows_written), (7, 1, 7));
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 1);
    let jobs = coord.recall_trace_job_payloads_for_testing(&handle);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].recalled_at_millis, NOW + 3);
    let rows = store.recent_recall_traces(BEFORE, AFTER).unwrap();
    assert_eq!(rows.iter().map(|row| row.recalled_at.as_str()).collect::<Vec<_>>(), vec![
        "2024-03-05T06:26:40.250Z", "2024-03-05T06:26:40.251Z",
        "2024-03-05T06:26:40.252Z", "2024-03-05T06:26:40.254Z",
        "2024-03-05T06:26:40.255Z", "2024-03-05T06:26:40.256Z",
        "2024-03-05T06:26:40.257Z",
    ]);
}
