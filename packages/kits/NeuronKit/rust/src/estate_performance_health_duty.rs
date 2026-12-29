//! estate_performance_health_duty.rs — production `PerformanceHealthDuty`.
//!
//! Rust twin of Swift `Maintenance/EstatePerformanceHealthDuty.swift`. The
//! `MaintenanceDaemon` calls `run_health_duty` once per 24 h (the gate lives in
//! `maintenance_cycle/maintenance_daemon_impl.rs`). Each call pages the estate
//! audit log from the caller's watermark, runs `timing_derivation::derive_timings`
//! over the window, and emits eleven `neuronkit.perf_health.*` metrics through
//! Intellectus.
//!
//! The scoped maintenance cycle reports when this duty is due. The governor
//! releases both its coordinator and maintenance guards before executing it,
//! so audit reads pass through the GLK coordinator without recursive locking.
//!
//! ── Watermark discipline ────────────────────────────────────────────────
//! The paging cursor is `HLC { physical_time: watermark_ms, logical_count: 0,
//! node_id: 0 }`. HLC ordering is (physical_time, logical_count, node_id), so
//! the cursor sits at the very start of the watermark millisecond. Events that
//! share that millisecond and carry a non-zero logical count or node id are
//! fetched again; `derive_timings`' `since_exclusive_ms` guard excludes their
//! captures from the measurement, so no row is measured twice. A watermark of 0
//! means "start of the log" and uses no cursor.
//!
//! ── Paging bound ────────────────────────────────────────────────────────
//! `PAGE_SIZE` events per page, at most `MAX_PAGES` pages per call, so one call
//! reads at most 20 000 events and a pathologically large estate cannot stall
//! the daemon. The returned watermark is the physical time of the last event
//! consumed, so the next call resumes where this one stopped.
//!
//! ── Emission ────────────────────────────────────────────────────────────
//! Every metric carries `ts` = the caller's `now_epoch_secs` (no wall clock) and
//! the single tag `estate` = the estate uuid in Swift's `UUID.uuidString` form
//! (uppercase, hyphenated). Units live in the name (`_ms`); `StatSample` has no
//! unit field in either port. An empty window emits nothing and returns the
//! input watermark, as Swift does.

mod estate_performance_health_duty_impl;
mod nearest_rank;
mod performance_health_duty_for_estate_performance_health_duty;

use std::sync::{Arc, Mutex};
use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};

/// Production adapter that derives INGEST and CYCLE timing samples from an
/// estate's audit log and reports them as `neuronkit.perf_health.*` metrics.
pub struct EstatePerformanceHealthDuty {
    coordinator: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    /// Pre-formatted `estate` tag value, computed once at construction.
    estate_tag: String,
}
