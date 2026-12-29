// estate_performance_health_duty/performance_health_duty_for_estate_performance_health_duty.rs
//
// `PerformanceHealthDuty` for `EstatePerformanceHealthDuty`.

use substrate_types::hlc::HLC;
use uuid::Uuid;
use crate::maintenance_cycle::PerformanceHealthDuty;
use crate::timing_derivation::{derive_timings, TimingAuditEvent};

use super::EstatePerformanceHealthDuty;

impl PerformanceHealthDuty for EstatePerformanceHealthDuty {
    /// Pages the audit log from `watermark_ms`, derives timings, emits the
    /// eleven perf-health metrics, and returns the new watermark.
    ///
    /// Returns `watermark_ms` unchanged, emitting nothing, when the log holds
    /// no events after the cursor. A store failure is returned as an error; the
    /// daemon then leaves its watermark and last-run time untouched so the next
    /// due cycle retries the same window.
    fn run_health_duty(
        &mut self,
        watermark_ms: i64,
        now_epoch_secs: f64,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let mut cursor: Option<HLC> = if watermark_ms > 0 {
            Some(HLC {
                physical_time: watermark_ms,
                logical_count: 0,
                node_id: 0,
            })
        } else {
            None
        };

        let mut events: Vec<TimingAuditEvent> = Vec::new();
        for _ in 0..Self::MAX_PAGES {
            let page = {
                let coordinator = self.coordinator.lock().map_err(|_| {
                    std::io::Error::other("performance-health coordinator lock poisoned")
                })?;
                coordinator.audit_events(&self.handle, cursor, Self::PAGE_SIZE)
                    .map_err(|error| std::io::Error::other(format!("audit events: {error:?}")))?
            };
            if page.is_empty() {
                break;
            }
            let page_len = page.len();
            cursor = page.last().map(|e| e.hlc);
            // Only verb, physical time, row id and reason feed the derivation.
            // The row id is rendered as a lowercase hyphenated uuid, the same
            // string form `timing_derivation` pairs captures and encode markers on.
            events.extend(page.into_iter().map(|e| TimingAuditEvent {
                verb: e.verb,
                physical_time_ms: e.hlc.physical_time,
                row_id: Uuid::from_u128(e.row_id.0).to_string(),
                reason: e.reason,
            }));
            if page_len < Self::PAGE_SIZE {
                // A short page means the log is exhausted for this window.
                break;
            }
        }

        if events.is_empty() {
            return Ok(watermark_ms);
        }

        // `since_exclusive_ms = watermark_ms` keeps captures at or before the
        // prior watermark out of the measurement (the exactly-once contract).
        let derivation = derive_timings(&events, watermark_ms);
        let ts = now_epoch_secs;

        self.emit_percentiles("neuronkit.perf_health.ingest", &derivation.ingest_exact_ms, ts);
        self.emit_percentiles(
            "neuronkit.perf_health.cycle_vector",
            &derivation.cycle_vector_ms,
            ts,
        );
        self.emit_percentiles("neuronkit.perf_health.cycle_novel", &derivation.cycle_novel_ms, ts);
        self.emit(
            "neuronkit.perf_health.cycle_novel_unbounded",
            derivation.cycle_novel_unbounded as f64,
            ts,
        );
        self.emit_percentiles(
            "neuronkit.perf_health.cycle_dreamt",
            &derivation.cycle_dreamt_ms,
            ts,
        );
        self.emit(
            "neuronkit.perf_health.cycle_dreamt_unbounded",
            derivation.cycle_dreamt_unbounded as f64,
            ts,
        );
        self.emit(
            "neuronkit.perf_health.ingest_sample_count",
            derivation.ingest_exact_ms.len() as f64,
            ts,
        );

        Ok(derivation.watermark_ms)
    }
}
