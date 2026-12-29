//! timing_derivation.rs — derives INGEST and CYCLE timing samples from audit markers.
//!
//! One derivation from audit markers to the INGEST and CYCLE timing metrics,
//! with two consumers: the benchmark harness (via the `moot_timing_report` MCP
//! tool) and the daily performance-health duty. `derive_timings` (timing_derivation/derive_timings.rs)
//! is the single source, so the two consumers cannot disagree.
//!
//! Inputs are the audit markers:
//!   capture           — per-row start (the write landing)
//!   encodeComplete    — per drain unit, anchored on the unit's first drawer,
//!                       reason "session=<id> rows=<n>"
//!   dreamStart/dreamEnd — estate-anchored cycle brackets
//!   reindexComplete   — estate-anchored basis-retrain completion, the
//!                       CYCLE tier-3 boundary
//!
//! Outputs: INGEST samples and bulk-throughput samples, and the four
//! CYCLE tiers per captured row — tier 1 lexical is 0 by construction, tier 2
//! vector == INGEST, tier 3 novel-term = first reindexComplete after the
//! capture (UNBOUNDED when no retrain has happened yet), tier 4 dreamt = first
//! dreamEnd after the capture.
//!
//! READ and WRITE times stay client-side stopwatches: HLC physical time is
//! millisecond-grained, reads need finer, and the write ack is a client
//! observation by definition.
//!
//! WATERMARK: the audit log is append-only. Callers page events via the audit
//! log's `iterate(after: …)` and feed them here with the previous watermark; the
//! returned watermark is the HLC physical time of the last event consumed. Pure
//! and deterministic: no clock, no I/O.
//!
//! Pairing semantics: a marker in the same
//! millisecond as the capture pairs (delta 0) — sub-millisecond encode is
//! real on an in-memory estate — and only captures strictly after the
//! watermark are measured, so a row is measured exactly once across scans.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod timing_audit_event;
mod derive_timings;
mod marker_rows;
mod first_at_or_after;

pub use timing_audit_event::TimingAuditEvent;
pub use derive_timings::derive_timings;

#[cfg(test)]
use marker_rows::marker_rows;

/// The derived timing samples for one scan window.
#[derive(Debug, Clone, Default)]
pub struct TimingDerivation {
    /// Exact per-row INGEST ms (rows=1 units only), sorted ascending.
    pub ingest_exact_ms: Vec<i64>,
    /// Bulk-unit throughput samples: (rows, wall_ms) per unit with rows > 1.
    pub ingest_bulk: Vec<(usize, i64)>,
    /// CYCLE tier-2 (vector) per anchored row — identical to ingest_exact_ms
    /// by construction; named so reports need not re-derive it.
    pub cycle_vector_ms: Vec<i64>,
    /// CYCLE tier-3 (novel-term) per captured row, sorted; unbounded rows are
    /// COUNTED, not averaged in and not silently dropped.
    pub cycle_novel_ms: Vec<i64>,
    pub cycle_novel_unbounded: usize,
    /// CYCLE tier-4 (dreamt) per captured row, sorted; unbounded counted.
    pub cycle_dreamt_ms: Vec<i64>,
    pub cycle_dreamt_unbounded: usize,
    /// HLC physical time of the last event consumed (the audit-log watermark).
    pub watermark_ms: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(verb: &str, t: i64, row: &str, reason: Option<&str>) -> TimingAuditEvent {
        TimingAuditEvent {
            verb: verb.to_string(),
            physical_time_ms: t,
            row_id: row.to_string(),
            reason: reason.map(str::to_string),
        }
    }

    /// Single-row unit: exact INGEST sample, tier 2 == INGEST, watermark at
    /// the last event.
    #[test]
    fn single_row_unit_exact_ingest() {
        let events = vec![
            ev("capture", 1000, "r1", None),
            ev("encodeComplete", 1040, "r1", Some("session=s1 rows=1")),
        ];
        let d = derive_timings(&events, 0);
        assert_eq!(d.ingest_exact_ms, vec![40]);
        assert_eq!(d.cycle_vector_ms, vec![40]);
        assert!(d.ingest_bulk.is_empty());
        assert_eq!(d.watermark_ms, 1040);
    }

    /// Bulk unit (rows>1): a throughput sample against the ANCHOR row's
    /// capture, never an exact per-row sample.
    #[test]
    fn bulk_unit_is_throughput_not_exact() {
        let events = vec![
            ev("capture", 1000, "r1", None),
            ev("capture", 1001, "r2", None),
            ev("encodeComplete", 1500, "r1", Some("session=s1 rows=2")),
        ];
        let d = derive_timings(&events, 0);
        assert!(d.ingest_exact_ms.is_empty());
        assert_eq!(d.ingest_bulk, vec![(2, 500)]);
    }

    /// Tier 3/4 pair each capture with the FIRST estate marker at-or-after
    /// it; rows with none are counted unbounded, never dropped.
    #[test]
    fn cycle_tiers_and_unbounded_counts() {
        let events = vec![
            ev("capture", 1000, "r1", None),
            ev("reindexComplete", 1200, "estate", Some("session=x rows=5")),
            ev("capture", 1300, "r2", None),
            ev("dreamEnd", 1400, "estate", None),
        ];
        let d = derive_timings(&events, 0);
        assert_eq!(d.cycle_novel_ms, vec![200]); // r1 → 1200
        assert_eq!(d.cycle_novel_unbounded, 1); // r2: no reindex after 1300
        assert_eq!(d.cycle_dreamt_ms, vec![100, 400]); // r2→1400, r1→1400
        assert_eq!(d.cycle_dreamt_unbounded, 0);
    }

    /// Watermark: captures at or before it are NOT re-measured, but the
    /// window's markers still advance the returned watermark — the exactly-
    /// once contract across successive scans.
    #[test]
    fn watermark_excludes_prior_captures() {
        let events = vec![
            ev("capture", 900, "r0", None), // at/before watermark: skip
            ev("capture", 1100, "r1", None),
            ev("encodeComplete", 1150, "r0", Some("session=s rows=1")),
            ev("encodeComplete", 1160, "r1", Some("session=s rows=1")),
        ];
        let d = derive_timings(&events, 1000);
        assert_eq!(d.ingest_exact_ms, vec![60]); // r1 only
        assert_eq!(d.watermark_ms, 1160);
    }

    /// Same-millisecond marker pairs with delta 0 (in-memory estates are
    /// genuinely sub-millisecond), and a missing rows= field defaults to 1.
    #[test]
    fn same_ms_pairs_and_reason_default() {
        let events = vec![
            ev("capture", 500, "r1", None),
            ev("encodeComplete", 500, "r1", None),
        ];
        let d = derive_timings(&events, 0);
        assert_eq!(d.ingest_exact_ms, vec![0]);
        assert_eq!(marker_rows(Some("session=abc rows=17")), Some(17));
        assert_eq!(marker_rows(Some("session=abc")), None);
        assert_eq!(marker_rows(None), None);
    }
}
