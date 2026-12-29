// timing_derivation/derive_timings.rs
//
// The `derive_timings` function.

use std::collections::HashMap;

use super::{TimingAuditEvent, TimingDerivation};
use super::marker_rows::marker_rows;
use super::first_at_or_after::first_at_or_after;

/// Derives INGEST and CYCLE samples from one window of audit events.
/// `events` must be in HLC order; `since_exclusive_ms` is the previous
/// watermark and bounds only the CAPTURES measured.
pub fn derive_timings(events: &[TimingAuditEvent], since_exclusive_ms: i64) -> TimingDerivation {
    let mut captures: Vec<(&str, i64)> = Vec::new();
    let mut encode_markers: Vec<(&str, i64, usize)> = Vec::new();
    let mut reindex_times: Vec<i64> = Vec::new();
    let mut dream_end_times: Vec<i64> = Vec::new();
    let mut watermark = since_exclusive_ms;

    for e in events {
        watermark = watermark.max(e.physical_time_ms);
        match e.verb.as_str() {
            "capture" => {
                if e.physical_time_ms > since_exclusive_ms {
                    captures.push((e.row_id.as_str(), e.physical_time_ms));
                }
            }
            "encodeComplete" => {
                let rows = marker_rows(e.reason.as_deref()).unwrap_or(1);
                encode_markers.push((e.row_id.as_str(), e.physical_time_ms, rows));
            }
            "reindexComplete" => reindex_times.push(e.physical_time_ms),
            "dreamEnd" => dream_end_times.push(e.physical_time_ms),
            _ => {}
        }
    }

    // First capture per row wins.
    let mut capture_by_row: HashMap<&str, i64> = HashMap::new();
    for (row, t) in &captures {
        capture_by_row.entry(row).or_insert(*t);
    }

    let mut ingest_exact: Vec<i64> = Vec::new();
    let mut bulk: Vec<(usize, i64)> = Vec::new();
    for (anchor, t, rows) in &encode_markers {
        let Some(&t0) = capture_by_row.get(anchor) else { continue };
        if *t < t0 {
            continue;
        }
        if *rows == 1 {
            ingest_exact.push(*t - t0);
        } else {
            bulk.push((*rows, *t - t0));
        }
    }
    ingest_exact.sort_unstable();

    reindex_times.sort_unstable();
    dream_end_times.sort_unstable();
    let mut novel: Vec<i64> = Vec::new();
    let mut novel_unbounded = 0usize;
    let mut dreamt: Vec<i64> = Vec::new();
    let mut dreamt_unbounded = 0usize;
    for (_, t) in &captures {
        match first_at_or_after(*t, &reindex_times) {
            Some(m) => novel.push(m - t),
            None => novel_unbounded += 1,
        }
        match first_at_or_after(*t, &dream_end_times) {
            Some(m) => dreamt.push(m - t),
            None => dreamt_unbounded += 1,
        }
    }
    novel.sort_unstable();
    dreamt.sort_unstable();

    TimingDerivation {
        cycle_vector_ms: ingest_exact.clone(),
        ingest_exact_ms: ingest_exact,
        ingest_bulk: bulk,
        cycle_novel_ms: novel,
        cycle_novel_unbounded: novel_unbounded,
        cycle_dreamt_ms: dreamt,
        cycle_dreamt_unbounded: dreamt_unbounded,
        watermark_ms: watermark,
    }
}
