// maintenance_cycle/maintenance_daemon_impl.rs
//
// Inherent impl of `MaintenanceDaemon`, with its private helpers `AGENT_NAME`, `DIARY_WING`, `HEALTH_DUTY_CADENCE_SECS`.
// Over 150 lines: one impl block, S-535.

use genius_locus_kit::VerbDispatchError;
use intellectus_lib::{report, StatSample};
use crate::lattice_anchor::EnrichmentStatus;
use crate::maintenance_decision;

use super::{
    ProposeFrameOut, MaintenanceDiaryEntry, MaintenanceCycleReport, MaintenancePolicy,
    MaintenanceDaemonState, MaintenanceSubstrateReader, MaintenanceProposalSink,
    PerformanceHealthDuty, DeferredHealthDuty, QID_RETRY_SCAN_CAP, MaintenanceDaemon,
    MaintenanceCategories,
};
use super::kind_tag::kind_tag;

const AGENT_NAME: &str = "maintenance-daemon";

const DIARY_WING: &str = "wing_maintenance-daemon";

/// 24 h cadence for the daily health duty (the same period as the THETA cadence).
const HEALTH_DUTY_CADENCE_SECS: f64 = 86_400.0;

impl MaintenanceDaemon {
    pub fn new(policy: MaintenancePolicy) -> Self {
        Self {
            policy,
            proposed_keys: std::collections::BTreeSet::new(),
            cycle_count: 0,
            last_fire_epoch_secs: None,
            last_audit_check_epoch_secs: None,
            performance_health_duty: None,
            last_performance_health_epoch_secs: None,
            performance_health_watermark_ms: 0,
        }
    }

    /// Attach a `PerformanceHealthDuty` that fires once per 24 h.
    /// The production adapter is `crate::estate_performance_health_duty::EstatePerformanceHealthDuty`,
    /// which the governor installs at construction; `None` (the default from `new`)
    /// disables the duty in test daemons.
    pub fn with_duty(mut self, duty: Box<dyn PerformanceHealthDuty>) -> Self {
        self.performance_health_duty = Some(duty);
        self
    }

    pub(super) fn health_duty_is_due(&self, now_epoch_secs: f64) -> bool {
        self.performance_health_duty.is_some() && match self.last_performance_health_epoch_secs {
            None => true,
            Some(last) => now_epoch_secs - last >= HEALTH_DUTY_CADENCE_SECS,
        }
    }

    /// Detach one due duty while recording its original cycle and retry window.
    pub(crate) fn take_due_health_duty(&mut self, now_epoch_secs: f64) -> Option<DeferredHealthDuty> {
        if !self.health_duty_is_due(now_epoch_secs) { return None; }
        Some(DeferredHealthDuty {
            duty: self.performance_health_duty.take()?,
            watermark_ms: self.performance_health_watermark_ms,
            now_epoch_secs,
            cycle: self.cycle_count,
        })
    }

    /// Restore the duty; only successful work advances its persisted state.
    pub(crate) fn complete_health_duty(&mut self, pending: DeferredHealthDuty, watermark: Option<i64>) {
        if let Some(watermark) = watermark {
            self.performance_health_watermark_ms = watermark;
            self.last_performance_health_epoch_secs = Some(pending.now_epoch_secs);
        }
        self.performance_health_duty = Some(pending.duty);
    }

    /// Export the daemon's across-cycle state for persistence.
    /// `proposed_keys` is emitted sorted (BTreeSet iterates in order) so the
    /// serialized value is byte-stable.
    pub fn daemon_state(&self) -> MaintenanceDaemonState {
        MaintenanceDaemonState {
            last_fire_epoch_secs: self.last_fire_epoch_secs,
            last_audit_check_epoch_secs: self.last_audit_check_epoch_secs,
            proposed_keys: self.proposed_keys.iter().cloned().collect(),
            cycle_count: self.cycle_count,
            last_performance_health_epoch_secs: self.last_performance_health_epoch_secs,
            performance_health_watermark_ms: self.performance_health_watermark_ms,
        }
    }

    /// Restore the daemon's across-cycle state from persistence.
    /// Called once at governor construction so a restart resumes the prior run's
    /// idempotency/cycle memory. Fields absent from older serialized states
    /// default to None/0 (`#[serde(default)]` on the fields).
    pub fn restore_state(&mut self, state: MaintenanceDaemonState) {
        self.last_fire_epoch_secs = state.last_fire_epoch_secs;
        self.last_audit_check_epoch_secs = state.last_audit_check_epoch_secs;
        self.proposed_keys = state.proposed_keys.into_iter().collect();
        self.cycle_count = state.cycle_count;
        self.last_performance_health_epoch_secs = state.last_performance_health_epoch_secs;
        self.performance_health_watermark_ms = state.performance_health_watermark_ms;
    }

    /// Interval-gated pump — the entry point for the resident loop.
    ///
    /// Gate semantics:
    /// - First call always fires (no prior fire timestamp).
    /// - Subsequent calls fire only when `policy.tick_interval_ms` has elapsed
    ///   since the last fire.
    /// - Returns `Ok(Some(report))` when the cycle ran, `Ok(None)` when the
    ///   interval has not elapsed.
    /// - Returns `Err` when the reader's scan fails. The fire timestamp is set
    ///   only after the cycle succeeds, so the next pump fires again.
    ///
    /// DETERMINISM: `now_epoch_secs` is injected by the caller. The daemon
    /// never reads `SystemTime::now()`. The caller (the resident pump loop)
    /// reads the clock once per tick and passes it to every daemon, guaranteeing
    /// that all daemons in a single tick operate on the same `now`.
    pub fn pump<R, S>(
        &mut self,
        now_epoch_secs: f64,
        reader: &R,
        sink: &mut S,
    ) -> Result<Option<MaintenanceCycleReport>, VerbDispatchError>
    where
        R: MaintenanceSubstrateReader,
        S: MaintenanceProposalSink,
    {
        // Gate: fire if this is the first call or the interval has elapsed.
        // Guard: treat a future `last_fire_epoch_secs` (a persisted timestamp
        // ahead of `now`) as "never fired" and fire immediately. A future epoch
        // can arise from a system clock warp backward (NTP step, VM snapshot
        // restore, test fixture injection). Without this guard, the gate would
        // return `now - future < interval` (a large negative ≥ interval only
        // after the clock catches up), permanently blocking the maintenance cycle.
        // The same guard applies in `due()`.
        let interval_secs = self.policy.tick_interval_ms as f64 / 1000.0;
        let should_fire = match self.last_fire_epoch_secs {
            None => true, // first call always fires
            Some(last) => last > now_epoch_secs || (now_epoch_secs - last) >= interval_secs,
        };
        if !should_fire {
            return Ok(None);
        }
        let report = self.run_cycle(now_epoch_secs, reader, sink)?;
        self.last_fire_epoch_secs = Some(now_epoch_secs);
        Ok(Some(report))
    }

    /// Cheap predicate: would `pump(now)` fire at `now`? Lets the resident
    /// governor SKIP building the EstateMaintenanceReader snapshot on ticks where
    /// the interval has not elapsed (maintenance fires every 5 min by default but
    /// the governor ticks sub-second). Mirrors the gate inside `pump`; does NOT
    /// mutate state.
    ///
    /// Guard: treat a future `last_fire_epoch_secs` as "never fired" and report
    /// due = true. A future epoch can arise from a clock warp backward; the guard
    /// here mirrors the `pump` guard above.
    pub fn due(&self, now_epoch_secs: f64) -> bool {
        let interval_secs = self.policy.tick_interval_ms as f64 / 1000.0;
        match self.last_fire_epoch_secs {
            None => true,
            Some(last) => last > now_epoch_secs || (now_epoch_secs - last) >= interval_secs,
        }
    }

    /// Run one maintenance cycle over every scan category, including the due duty.
    /// The caller must not hold locks that its duty needs to acquire.
    /// Returns the reader's scan error unchanged; the health duty does not run then.
    pub fn run_cycle<R, S>(
        &mut self,
        now_epoch_secs: f64,
        reader: &R,
        sink: &mut S,
    ) -> Result<MaintenanceCycleReport, VerbDispatchError>
    where
        R: MaintenanceSubstrateReader,
        S: MaintenanceProposalSink,
    {
        let report = self.run_cycle_scoped(now_epoch_secs, reader, sink, MaintenanceCategories::ALL)?;
        if let Some(mut pending) = self.take_due_health_duty(now_epoch_secs) {
            let watermark = pending.run();
            self.complete_health_duty(pending, watermark);
        }
        Ok(report)
    }

    /// Run one maintenance cycle (steps 0-6) against the seams over the
    /// selected scan categories only. The standing signals call this with
    /// one category each so every category runs on its own signal cadence;
    /// an unselected category is handed an empty input to the decision core.
    /// The audit-chain monitor (on its own cadence) and the I-3
    /// forbidden-combination scan are not categories: the forbidden scan
    /// runs on every call, whatever `categories` selects.
    ///
    /// The health duty is reported as due, not executed: the governor releases
    /// its reader/coordinator and maintenance guards before running that work.
    ///
    /// Returns the reader's scan error unchanged. The scan is the first step,
    /// so on that error the cycle calls no sink method, emits no metric and
    /// leaves the daemon state as it was.
    ///
    /// DETERMINISM: `now_epoch_secs` is the injected timestamp the caller
    /// supplies. Neither dreaming nor maintenance reads the system clock
    /// internally; the clock is owned by the caller.
    pub fn run_cycle_scoped<R, S>(
        &mut self,
        now_epoch_secs: f64,
        reader: &R,
        sink: &mut S,
        categories: MaintenanceCategories,
    ) -> Result<MaintenanceCycleReport, VerbDispatchError>
    where
        R: MaintenanceSubstrateReader,
        S: MaintenanceProposalSink,
    {
        // The reader seam returns one snapshot for every category; the
        // per-category gate below is what keeps an unselected category out
        // of the core. The forbidden ids are not gated (see the doc above).
        let scan = reader.scan()?;
        let aged_active: &[maintenance_decision::AgedRow] =
            if categories.decay { &scan.aged_active } else { &[] };
        let aged_tombstoned: &[maintenance_decision::AgedRow] =
            if categories.tombstone { &scan.aged_tombstoned } else { &[] };
        let reference_drift: &[maintenance_decision::DriftRow] =
            if categories.by_reference { &scan.reference_drift } else { &[] };

        // ── Step 0: audit-chain integrity monitor cadence (§ 9 C-4) ─────────
        // The audit verdict is consumed only when DUE, tracked independently of
        // the scan tick via `last_audit_check_epoch_secs` so a slow full-chain
        // verify need not run every cycle. The first run always checks (None).
        // With the default config (audit interval == tick interval) the check
        // runs every fired cycle; the cadence only diverges from the tick when
        // an operator sets `audit_check_interval_ms` larger than `tick_interval_ms`.
        //
        // NOTE: the reader's `scan()` computes the verdict every call; gating it
        // here means a verdict is consumed and a proposal emitted only on the
        // audit cadence. Avoiding the verify work when not due would require
        // splitting the reader seam — a performance refinement with no
        // proposal or state effect.
        let audit_due = match self.last_audit_check_epoch_secs {
            None => true,
            Some(last) => {
                (now_epoch_secs - last) * 1000.0 >= self.policy.audit_check_interval_ms as f64
            }
        };
        let audit_input = if audit_due { scan.audit } else { None };
        if audit_due {
            self.last_audit_check_epoch_secs = Some(now_epoch_secs);
        }
        let audit_checked = audit_due;

        // Delegate every decision to the pure core (steps 0-4).
        let outcome = maintenance_decision::decide(&maintenance_decision::Inputs {
            audit: audit_input,
            forbidden_drawer_ids: &scan.forbidden_drawer_ids,
            aged_active,
            decay_window_seconds: self.policy.decay_window_seconds,
            aged_tombstoned,
            tombstone_grace_seconds: self.policy.tombstone_grace_seconds,
            reference_drift,
            by_reference_drift_threshold: self.policy.by_reference_drift_threshold,
            already_proposed_keys: &self.proposed_keys,
        });
        // B-4 idempotency: a key enters the "already proposed" memory ONLY
        // after the sink reports its proposal written, per key in the loop
        // below. A refused or failed proposal leaves the key out, so the next
        // cycle proposes it again; the cycle carries on either way.

        // Emit one proposal per cleared decision, in the core's scan order.
        let mut proposals_emitted: Vec<ProposeFrameOut> = Vec::new();
        for d in &outcome.emitted {
            let detail = d.detail_value.map(|v| v.to_string()).unwrap_or_default();
            let frame = ProposeFrameOut {
                target: d.target.clone(),
                kind: kind_tag(d.category).to_string(),
                justification: format!("maintenance: {:?} on {} {}", d.category, d.target, detail),
            };
            if sink.propose(frame.clone()).is_ok() {
                self.proposed_keys.insert(d.key.clone());
                proposals_emitted.push(frame);
            }
        }

        // ── Step 5.5: QID-pending enrichment retry + completion ──────────────
        //
        // Re-run `infer_lattice_anchor` for each drawer supplied by the reader
        // seam (bounded to `QID_RETRY_SCAN_CAP` rows). Two terminal outcomes;
        // a row stays at qid_pending only when the sink refuses or fails its
        // enrichment proposal, and is retried next cycle:
        //
        //   • RESOLVED (wikidata_qid != None): flip enrichment-status bits
        //     (36-41) from qid_pending (1) to qid_completed (2) via the sink.
        //
        //   • UNRESOLVED (wikidata_qid == None): deterministic re-inference
        //     produced no Q-ID, so retrying again is futile (same pinned
        //     artifacts → same nil). Leaving the row at qid_pending would be
        //     DURABLE pending state, which the beta gate forbids. Instead the
        //     daemon files a real enrichment proposal (kind "enrichment",
        //     carrying the drawer target + resolved MDCC code) and flips the
        //     status to the terminal in-workflow state qid_proposed (4) once
        //     the sink reports the proposal written. The
        //     qid_pending scan does not re-pick qid_proposed rows, so the row
        //     leaves the retry backlog; proposal acceptance completes it.
        //
        // Provenance bit arithmetic:
        //   mask  = 0x3F << 36  (6-bit field, shift 36)
        //   new   = (old & !mask) | (status.raw() << 36)
        //
        // B-10a: the reader returned these rows through an internal maintenance
        // scan — no trace_limit, no recall-trace rows written.
        // Determinism: `now_epoch_secs` is the caller's injected clock.
        let qid_batch = &scan.qid_pending_drawers;
        let qid_retried = qid_batch.len().min(QID_RETRY_SCAN_CAP);
        // Emit the qid_retry counter before processing.
        {
            let mut tags = std::collections::HashMap::new();
            tags.insert("cycle".to_string(), (self.cycle_count + 1).to_string());
            report!(StatSample::metric(
                "neuronkit.enrichment.qid_retry".to_string(),
                qid_retried as f64,
                tags,
                now_epoch_secs,
            ));
        }
        let mut qid_resolved: usize = 0;
        let mut qid_proposed: usize = 0;
        // qid_still_pending counts unresolved rows whose enrichment proposal the
        // sink refused or failed to write: their status is left at qid_pending,
        // so the next cycle retries them.
        let mut qid_still_pending: usize = 0;
        let enrichment_status_mask: i64 = 0x3F << 36;

        for row in qid_batch.iter().take(QID_RETRY_SCAN_CAP) {
            let inference = crate::infer_lattice_anchor(&row.content);
            if inference.wikidata_qid.is_some() {
                // RESOLVED: flip bits 36-41 to qid_completed (2).
                let new_provenance = (row.provenance & !enrichment_status_mask)
                    | (i64::from(EnrichmentStatus::QidCompleted.raw()) << 36);
                sink.update_enrichment_status(&row.id, new_provenance, now_epoch_secs);
                qid_resolved += 1;
            } else {
                // UNRESOLVED: file an enrichment proposal and move to the
                // terminal in-workflow state qid_proposed (4). `inference.code`
                // is empty only for a wholly-unresolved concept (Mode C); record
                // "unresolved" in that case so reviewers know no code was found.
                let code_context = if inference.code.is_empty() {
                    "unresolved".to_string()
                } else {
                    inference.code.clone()
                };
                let filed = sink.propose(ProposeFrameOut {
                    target: row.id.clone(),
                    kind: "enrichment".to_string(),
                    justification: format!(
                        "maintenance: Q-ID unresolved by deterministic inference for \
drawer {} (mdcc: {}); enrichment proposal filed for human/agent Q-ID assignment",
                        row.id, code_context
                    ),
                });
                if filed.is_err() {
                    qid_still_pending += 1;
                    continue;
                }
                let new_provenance = (row.provenance & !enrichment_status_mask)
                    | (i64::from(EnrichmentStatus::QidProposed.raw()) << 36);
                sink.update_enrichment_status(&row.id, new_provenance, now_epoch_secs);
                qid_proposed += 1;
            }
        }

        // Emit per-cycle QID outcome counters (qid_resolved, qid_proposed,
        // qid_still_pending).
        {
            let cycle_tag = (self.cycle_count + 1).to_string();
            let mut tags_resolved = std::collections::HashMap::new();
            tags_resolved.insert("cycle".to_string(), cycle_tag.clone());
            report!(StatSample::metric(
                "neuronkit.enrichment.qid_resolved".to_string(),
                qid_resolved as f64,
                tags_resolved,
                now_epoch_secs,
            ));
            let mut tags_proposed = std::collections::HashMap::new();
            tags_proposed.insert("cycle".to_string(), cycle_tag.clone());
            report!(StatSample::metric(
                "neuronkit.enrichment.qid_proposed".to_string(),
                qid_proposed as f64,
                tags_proposed,
                now_epoch_secs,
            ));
            let mut tags_pending = std::collections::HashMap::new();
            tags_pending.insert("cycle".to_string(), cycle_tag);
            report!(StatSample::metric(
                "neuronkit.enrichment.qid_still_pending".to_string(),
                qid_still_pending as f64,
                tags_pending,
                now_epoch_secs,
            ));
        }

        // ── Step 5.9: node-tree invariant verification ────────────
        // Checks the node-tree containment invariants visible in the drawer
        // corpus the adapter already gathered. Only the partial I-NT-3 check
        // runs here: every drawer must have a non-empty parent_node_id. The
        // other invariants need node-table reads that this step does not perform.
        let mut node_invariant_violations: usize = 0;
        for row in &scan.node_invariant_rows {
            if row.parent_node_id.is_empty() {
                node_invariant_violations += 1;
                let mut tags = std::collections::HashMap::new();
                tags.insert("drawer_id".to_string(), row.drawer_id.clone());
                report!(StatSample::metric(
                    "neuronkit.node_invariant.empty_parent".to_string(),
                    1.0,
                    tags,
                    now_epoch_secs,
                ));
            }
        }

        // Per-cycle violation counter.
        {
            let mut tags = std::collections::HashMap::new();
            tags.insert("cycle".to_string(), (self.cycle_count + 1).to_string());
            report!(StatSample::metric(
                "neuronkit.node_invariant.violations".to_string(),
                node_invariant_violations as f64,
                tags,
                now_epoch_secs,
            ));
        }

        // Step 6: exactly one diary entry. The summary text includes QID and
        // node-invariant telemetry.
        self.cycle_count += 1;
        let entry = MaintenanceDiaryEntry {
            agent_name: AGENT_NAME.to_string(),
            entry: format!(
                "maintenance cycle {}: audit-checked {}, decay {}, tombstone {}, \
byReference-drift {}, proposed {}, suppressed {}, \
qid-retried {}, qid-resolved {}, qid-proposed {}, qid-pending {}, \
node-invariant-violations {}",
                self.cycle_count,
                audit_checked,
                outcome.decay_candidates,
                outcome.tombstone_candidates,
                outcome.by_reference_drifts,
                proposals_emitted.len(),
                outcome.suppressed_duplicates,
                qid_retried,
                qid_resolved,
                qid_proposed,
                qid_still_pending,
                node_invariant_violations
            ),
            topic: "maintenance-cycle".to_string(),
            wing: DIARY_WING.to_string(),
            room: "diary".to_string(),
        };
        sink.record_cycle_diary(entry.clone());

        // Step 6.5 reports work only: the governor must release its coordinator
        // and maintenance guards before the duty can read through GLK.
        let health_duty_due = self.health_duty_is_due(now_epoch_secs);

        Ok(MaintenanceCycleReport {
            health_duty_due,
            audit_checked,
            proposals_emitted,
            decay_candidates: outcome.decay_candidates,
            tombstone_candidates: outcome.tombstone_candidates,
            by_reference_drifts: outcome.by_reference_drifts,
            suppressed_duplicates: outcome.suppressed_duplicates,
            diary_entry: entry,
            qid_retried,
            qid_resolved,
            qid_proposed,
            qid_still_pending,
            node_invariant_violations,
        })
    }
}
