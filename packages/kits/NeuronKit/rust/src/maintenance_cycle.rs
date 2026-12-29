//! The maintenance daemon's per-cycle ORCHESTRATION (NEURONKIT_SPEC § 4 I-3,
//! § 5 B-4a, § 9 C-4; steps 0-6) over seam traits. Where `maintenance_decision`
//! owns the DECISIONS (key formats, scan order, thresholds, B-4 dedup),
//! this module owns the SEQUENCE: read the gathered scan inputs from the
//! reader seam, delegate to `maintenance_decision::decide`, emit one
//! proposal per cleared decision (the proposal kind chosen from the
//! category), carry `proposed_keys` across cycles, and write exactly one
//! diary entry (step 6).
//!
//! ── Same seam boundary as dreaming_cycle ─────────────────────────────
//! The estate-bound reads (active/tombstoned drawers, the I-3 secret-AND-
//! public bitmap, the drift observations) and the GLK-owned
//! `AuditChainVerifier.verify` are the ADAPTER's job; the reader seam
//! yields their identity-free results (the `maintenance_decision` input
//! shapes + an `AuditVerdict`). The write seam's `propose` goes through
//! `EstateMaintenanceSink` (the production adapter), which writes through the
//! GLK coordinator: drawer-target proposals through GLK `propose`, and
//! audit-integrity and by-reference-drift proposals through GLK
//! `propose_system_state`. A refused or failed `propose` leaves the key out of
//! `proposed_keys`, so it is proposed again next cycle (B-4). The
//! orchestration is tested with deterministic fakes in this module's test suite.
//!
//! Determinism: no clock, no RNG. The daemon carries `cycle_count`; all
//! time-derived inputs (ages, the audit verdict) arrive through the seam.
//
// Over 150 lines only because the inline test module stays in the root so test IDs hold (S-540); the code above the tests is 75 lines, not counting the 4 test-only import lines.

mod node_invariant_row;
mod propose_frame_out;
mod maintenance_diary_entry;
mod maintenance_cycle_report;
mod maintenance_policy;
mod default_for_maintenance_policy;
mod maintenance_policy_store;
mod maintenance_daemon_state;
mod in_memory_maintenance_policy_store;
mod in_memory_maintenance_policy_store_impl;
mod maintenance_policy_store_for_in_memory_maintenance_policy_store;
mod qid_pending_row;
mod maintenance_scan;
mod maintenance_substrate_reader;
mod maintenance_proposal_sink;
mod performance_health_duty;
mod deferred_health_duty;
mod deferred_health_duty_impl;
mod maintenance_daemon_impl;
mod qid_retry_scan_cap;
mod kind_tag;
mod maintenance_daemon;
mod maintenance_categories;
mod maintenance_categories_impl;
#[cfg(test)]
mod refused_proposal_tests;
#[cfg(test)]
mod forbidden_scan_tests;

pub use node_invariant_row::NodeInvariantRow;
pub use propose_frame_out::ProposeFrameOut;
pub use maintenance_diary_entry::MaintenanceDiaryEntry;
pub use maintenance_cycle_report::MaintenanceCycleReport;
pub use maintenance_policy::MaintenancePolicy;
pub use maintenance_policy_store::MaintenancePolicyStore;
pub use maintenance_daemon_state::MaintenanceDaemonState;
pub use in_memory_maintenance_policy_store::InMemoryMaintenancePolicyStore;
pub use qid_pending_row::QidPendingRow;
pub use maintenance_scan::MaintenanceScan;
pub use maintenance_substrate_reader::MaintenanceSubstrateReader;
pub use maintenance_proposal_sink::MaintenanceProposalSink;
pub use performance_health_duty::PerformanceHealthDuty;
pub(crate) use deferred_health_duty::DeferredHealthDuty;
pub(crate) use qid_retry_scan_cap::QID_RETRY_SCAN_CAP;
pub use maintenance_daemon::MaintenanceDaemon;
pub use maintenance_categories::MaintenanceCategories;

#[cfg(test)]
use crate::maintenance_decision::{AgedRow, AuditVerdict, DriftRow};
#[cfg(test)]
use genius_locus_kit::VerbDispatchError;

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) struct FakeReader {
        pub(super) scan: MaintenanceScan,
    }
    impl MaintenanceSubstrateReader for FakeReader {
        fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError> {
            Ok(self.scan.clone())
        }
    }

    #[derive(Default)]
    pub(super) struct RecordingSink {
        pub(super) proposals: Vec<ProposeFrameOut>,
        pub(super) diaries: Vec<MaintenanceDiaryEntry>,
        /// (row_id, new_provenance) pairs from QID-pending retry writes.
        pub(super) enrichment_updates: Vec<(String, i64)>,
        /// Proposal kinds the sink refuses: `propose` returns Err and records nothing.
        pub(super) refuse_kinds: Vec<String>,
    }
    impl MaintenanceProposalSink for RecordingSink {
        fn propose(&mut self, frame: ProposeFrameOut) -> Result<(), String> {
            if self.refuse_kinds.contains(&frame.kind) {
                return Err(format!("refused {}", frame.kind));
            }
            self.proposals.push(frame);
            Ok(())
        }
        fn record_cycle_diary(&mut self, entry: MaintenanceDiaryEntry) {
            self.diaries.push(entry);
        }
        fn update_enrichment_status(
            &mut self,
            row_id: &str,
            new_provenance: i64,
            _now_epoch_secs: f64,
        ) {
            self.enrichment_updates.push((row_id.to_string(), new_provenance));
        }
    }

    pub(super) fn aged(id: &str, age: f64) -> AgedRow {
        AgedRow {
            id: id.to_string(),
            age_seconds: age,
        }
    }
    fn drift(key: &str, f: f32) -> DriftRow {
        DriftRow {
            key: key.to_string(),
            drift_fraction: f,
        }
    }

    pub(super) fn full_scan() -> MaintenanceScan {
        MaintenanceScan {
            audit: Some(AuditVerdict {
                valid: true,
                first_broken_at_millis: None,
                rejected_entry_count: 0,
            }),
            forbidden_drawer_ids: vec![],
            aged_active: vec![aged("d-old", 3_000_000.0), aged("d-new", 1.0)],
            aged_tombstoned: vec![aged("d-tomb", 700_000.0)],
            reference_drift: vec![drift("ref-1", 0.5)],
            qid_pending_drawers: vec![],
            node_invariant_rows: vec![],
        }
    }

    // MC-1: all three scan categories emit (valid chain adds no audit
    // proposal); the report counts and the single diary entry are assembled.
    #[test]
    fn mc1_all_three_categories_emit_and_report() {
        let reader = FakeReader { scan: full_scan() };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(report.proposals_emitted.len(), 3);
        assert_eq!(report.decay_candidates, 1);
        assert_eq!(report.tombstone_candidates, 1);
        assert_eq!(report.by_reference_drifts, 1);
        assert!(report.audit_checked);
        // decay + tombstone both map to the mutateCandidate kind.
        let mutate = report
            .proposals_emitted
            .iter()
            .filter(|f| f.kind == "mutateCandidate")
            .count();
        assert_eq!(mutate, 2);
        assert_eq!(sink.diaries.len(), 1);
        assert_eq!(sink.diaries[0].wing, "wing_maintenance-daemon");
        assert_eq!(
            sink.diaries[0].entry,
            "maintenance cycle 1: audit-checked true, decay 1, tombstone 1, \
byReference-drift 1, proposed 3, suppressed 0, \
qid-retried 0, qid-resolved 0, qid-proposed 0, qid-pending 0, \
node-invariant-violations 0"
        );
        // No pending drawers were seeded — QID telemetry all zero.
        assert_eq!(report.qid_retried, 0);
        assert_eq!(report.qid_resolved, 0);
        assert_eq!(report.qid_still_pending, 0);
        assert_eq!(report.node_invariant_violations, 0);
    }

    // MC-2: a tampered audit chain emits exactly the audit-integrity
    // proposal, target audit-break-<millis>.
    //
    // This test injects a fake `AuditVerdict { valid: false, .. }` directly
    // — it exercises `decide`'s HLC-reversal branch but never the real
    // `UnifiedAuditLog` ingress / `AuditChainVerifier`. See
    // `mc2b_real_tampered_entry_rejected_at_ingress_emits_integrity_proposal`
    // below for the real-path coverage.
    #[test]
    fn mc2_tampered_audit_emits_integrity() {
        let scan = MaintenanceScan {
            audit: Some(AuditVerdict {
                valid: false,
                first_broken_at_millis: Some(2000),
                rejected_entry_count: 0,
            }),
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");
        assert_eq!(report.proposals_emitted.len(), 1);
        assert_eq!(report.proposals_emitted[0].target, "audit-break-2000");
        assert_eq!(report.proposals_emitted[0].kind, "other:audit_integrity");
    }

    // MC-2b: drives the REAL path. Unlike
    // MC-2 above (a fake verdict struct literal), this test builds a real
    // `genius_locus_kit::UnifiedAuditLog`, tampers an entry (mutates a
    // public field post-construction so its stored id no longer matches its
    // content hash — the same technique `audit/verifier.rs`'s
    // `av3_tampered_entry_rejected_at_add_boundary` test uses), feeds it
    // through the REAL `add()` ingress (the entry is rejected;
    // `rejected_count()` observes it), runs the REAL `AuditChainVerifier`
    // over what remains (vacuously valid — the tampered entry never
    // reached the walk), and derives a real `AuditVerdict` from both. Only
    // then does it hand that verdict to the daemon via the `FakeReader`
    // seam (the seam itself stays a fake — only the estate reads are
    // faked, per the established pattern; the audit primitives are real).
    #[test]
    fn mc2b_real_tampered_entry_rejected_at_ingress_emits_integrity_proposal() {
        use genius_locus_kit::audit::{
            AuditChainVerifier, AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog,
            UnifiedAuditValue, UnifiedAuditVerb,
        };
        use substrate_types::hlc::HLC;

        let honest = UnifiedAuditEntry::new(
            AuditTier::Locus,
            HLC::new(1_000, 0, 1),
            UnifiedAuditVerb::Capture,
            EntryUUID([7u8; 16]),
            "content".to_string(),
            UnifiedAuditValue::Null,
            UnifiedAuditValue::StringValue("x".to_string()),
            None,
        );
        let mut tampered = UnifiedAuditEntry::new(
            AuditTier::Locus,
            HLC::new(2_000, 0, 1),
            UnifiedAuditVerb::Mutate,
            EntryUUID([7u8; 16]),
            "content".to_string(),
            UnifiedAuditValue::StringValue("a".to_string()),
            UnifiedAuditValue::StringValue("b".to_string()),
            None,
        );
        // Alter a field WITHOUT recomputing the id — simulates the forgery
        // a hostile peer (or corrupted decode) might supply. The stored id
        // no longer matches the wire encoding of the mutated entry.
        tampered.field_path = "provenance".to_string();

        let mut log = UnifiedAuditLog::new();
        log.add(honest);
        log.add(tampered); // rejected at the real add() boundary

        assert_eq!(log.count(), 1, "only the honest entry was admitted");
        assert_eq!(log.rejected_count(), 1, "the real ingress path counted the rejection");

        let report = AuditChainVerifier::verify(&log);
        assert!(report.valid, "the walked chain is vacuously valid — the tampered entry never reached it");

        let audit_verdict = AuditVerdict {
            valid: report.valid,
            first_broken_at_millis: report.first_broken_at_millis,
            rejected_entry_count: log.rejected_count(),
        };

        let scan = MaintenanceScan {
            audit: Some(audit_verdict),
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(report.proposals_emitted.len(), 1, "the ingress rejection is alerted via exactly one integrity proposal");
        assert_eq!(report.proposals_emitted[0].target, "audit-rejected-1");
        assert_eq!(report.proposals_emitted[0].kind, "other:audit_integrity");
    }

    // MC-3: a second cycle over unchanged state proposes nothing new — all
    // three suppressed by the B-4 idempotency memory; counts still report
    // the crossers; the diary's cycle index advances.
    #[test]
    fn mc3_second_cycle_suppresses_all() {
        let reader = FakeReader { scan: full_scan() };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());

        let first = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");
        assert_eq!(first.proposals_emitted.len(), 3);

        let second = d.run_cycle(1_300_000.0, &reader, &mut sink).expect("maintenance cycle");
        assert_eq!(second.proposals_emitted.len(), 0);
        assert_eq!(second.suppressed_duplicates, 3);
        assert_eq!(second.decay_candidates, 1, "counts still report crossers");
        assert!(sink.diaries[1].entry.starts_with("maintenance cycle 2:"));
        assert!(sink.diaries[1].entry.contains("proposed 0, suppressed 3"));
        assert!(sink.diaries[1].entry.contains("qid-retried 0, qid-resolved 0, qid-proposed 0, qid-pending 0, node-invariant-violations 0"));
    }

    // MPS-1: InMemoryMaintenancePolicyStore starts empty; save then load
    // returns the saved policy (in-memory round-trip).
    #[test]
    fn mps1_in_memory_store_empty_then_round_trip() {
        let mut store = InMemoryMaintenancePolicyStore::new(None);
        assert!(store.load_policy().is_none(), "empty store returns None");
        let custom = MaintenancePolicy {
            tick_interval_ms: 60_000,
            audit_check_interval_ms: 120_000,
            decay_window_seconds: 1_296_000.0, // 15 days
            tombstone_grace_seconds: 302_400.0,  // 3.5 days
            by_reference_drift_threshold: 0.10,
        };
        store.save_policy(custom);
        let loaded = store.load_policy();
        assert_eq!(loaded, Some(custom), "load returns saved policy");
    }

    // MPS-2: seed the store with an initial policy; overwrite with a second;
    // the second is returned.
    #[test]
    fn mps2_save_overwrites_previous() {
        let initial = MaintenancePolicy::default();
        let mut store = InMemoryMaintenancePolicyStore::new(Some(initial));
        assert_eq!(store.load_policy(), Some(initial));

        let updated = MaintenancePolicy {
            tick_interval_ms: 10_000,
            ..initial
        };
        store.save_policy(updated);
        assert_eq!(store.load_policy(), Some(updated), "second save overwrites first");
    }

    // ─── Pump cadence tests ───

    fn empty_reader() -> FakeReader {
        FakeReader { scan: MaintenanceScan::default() }
    }

    // PC-M1: the first pump call always fires (no prior fire timestamp).
    #[test]
    fn pc_m1_pump_first_call_always_fires() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        // tick_interval_ms = 300_000 (5 min). At t=0 there is no prior fire.
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let result = d.pump(0.0, &reader, &mut sink).expect("maintenance pump");
        assert!(result.is_some(), "first pump call must always fire");
    }

    // PC-M2: a call before the interval has elapsed returns None.
    #[test]
    fn pc_m2_pump_skips_before_interval() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy { tick_interval_ms: 300_000, ..MaintenancePolicy::default() });
        // First call fires (t=0).
        let first = d.pump(0.0, &reader, &mut sink).expect("maintenance pump");
        assert!(first.is_some(), "first call must fire");
        // Second call at t=299 s — interval (300 s) has not elapsed.
        let before = d.pump(299.0, &reader, &mut sink).expect("maintenance pump");
        assert!(before.is_none(), "call before interval must return None");
    }

    // PC-M3: a call at exactly the interval boundary fires.
    #[test]
    fn pc_m3_pump_fires_at_interval() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy { tick_interval_ms: 300_000, ..MaintenancePolicy::default() });
        // First call fires at t=0.
        let _ = d.pump(0.0, &reader, &mut sink).expect("maintenance pump");
        // Call at t=300 s — exactly at the interval boundary.
        let at_boundary = d.pump(300.0, &reader, &mut sink).expect("maintenance pump");
        assert!(at_boundary.is_some(), "call at interval boundary must fire");
    }

    // ─── QID-pending enrichment retry batch ───────────────

    pub(super) fn pending_row(id: &str, content: &str, provenance: i64) -> QidPendingRow {
        QidPendingRow {
            id: id.to_string(),
            content: content.to_string(),
            provenance,
        }
    }

    // No pending drawers → all QID counters are zero.
    #[test]
    fn board14_r1_zero_pending_all_counters_zero() {
        let reader = FakeReader { scan: MaintenanceScan::default() };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(report.qid_retried, 0);
        assert_eq!(report.qid_resolved, 0);
        assert_eq!(report.qid_still_pending, 0);
        assert!(sink.enrichment_updates.is_empty(), "no writes when no pending drawers");
    }

    // Completion: unresolved pending drawers do NOT stay pending —
    // empty content → infer_lattice_anchor returns wikidata_qid = None → the
    // daemon files an enrichment proposal and flips the status to qid_proposed
    // (4). No drawer is left durable-pending.
    #[test]
    fn board14_r2_unresolved_reaches_qid_proposed_terminal() {
        let qid_pending_bit: i64 = 1 << 36; // enrichment-status qid_pending (1)
        let qid_proposed_bit: i64 = 4 << 36; // enrichment-status qid_proposed (4)
        let scan = MaintenanceScan {
            qid_pending_drawers: vec![
                pending_row("row-a", "", qid_pending_bit),
                pending_row("row-b", "", qid_pending_bit),
            ],
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(report.qid_retried, 2);
        assert_eq!(report.qid_resolved, 0);
        // Terminal: both reached qid_proposed, none durable-pending.
        assert_eq!(report.qid_proposed, 2);
        assert_eq!(report.qid_still_pending, 0);
        // One enrichment proposal AND one status write per unresolved drawer.
        let enrichment_proposals = sink
            .proposals
            .iter()
            .filter(|f| f.kind == "enrichment")
            .count();
        assert_eq!(enrichment_proposals, 2);
        assert_eq!(sink.enrichment_updates.len(), 2);
        for (_, prov) in &sink.enrichment_updates {
            assert_eq!(prov & (0x3F << 36), qid_proposed_bit,
                "status must be flipped to qid_proposed (4)");
        }
        // Counter invariant: retried == resolved + proposed + still_pending.
        assert_eq!(
            report.qid_retried,
            report.qid_resolved + report.qid_proposed + report.qid_still_pending
        );
    }

    // Counter integrity holds across outcomes — retried == resolved
    // + still-pending. Uses real infer_lattice_anchor; exact resolution depends
    // on FDC artifacts, so we only assert the structural invariant.
    #[test]
    fn board14_r3_counter_integrity_holds() {
        let qid_pending_bit: i64 = 1 << 36;
        let scan = MaintenanceScan {
            qid_pending_drawers: vec![
                pending_row("row-0", "content zero", qid_pending_bit),
                pending_row("row-1", "content one", qid_pending_bit),
                pending_row("row-2", "content two", qid_pending_bit),
            ],
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(report.qid_retried, 3);
        assert_eq!(
            report.qid_retried,
            report.qid_resolved + report.qid_proposed + report.qid_still_pending,
            "retried == resolved + proposed + still_pending"
        );
        // No drawer ends durable-pending: every retried drawer reaches a
        // terminal (resolved or proposed).
        assert_eq!(report.qid_still_pending, 0);
        // One enrichment-status write per resolved drawer AND per proposed
        // drawer (both flip the status field).
        assert_eq!(
            sink.enrichment_updates.len(),
            report.qid_resolved + report.qid_proposed
        );
    }

    // Resolved drawers get provenance bits flipped to qid_completed.
    // Conditional on at least one resolving; uses the "mathematics" content.
    #[test]
    fn board14_r4_resolved_provenance_bits_flipped() {
        let qid_pending_bit: i64 = 1 << 36; // bits 36-41 == 1
        let qid_completed_bit: i64 = 2 << 36; // bits 36-41 == 2

        let scan = MaintenanceScan {
            qid_pending_drawers: vec![
                pending_row("row-math", "mathematics", qid_pending_bit),
            ],
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(report.qid_retried, 1);
        assert_eq!(
            report.qid_retried,
            report.qid_resolved + report.qid_proposed + report.qid_still_pending
        );
        // Either way the row reaches a terminal — never durable-pending.
        assert_eq!(report.qid_still_pending, 0);

        let qid_proposed_bit: i64 = 4 << 36; // bits 36-41 == 4
        if report.qid_resolved == 1 {
            // Resolved path: status flipped to qid_completed (2).
            assert_eq!(sink.enrichment_updates.len(), 1);
            let (written_id, written_prov) = &sink.enrichment_updates[0];
            assert_eq!(written_id, "row-math");
            let written_bits = written_prov & (0x3F << 36);
            assert_eq!(written_bits, qid_completed_bit,
                "bits 36-41 must be flipped to qid_completed (2)");
        } else {
            // Unresolved path: an enrichment proposal was filed and the status
            // flipped to qid_proposed (4) — the terminal in-workflow state.
            assert_eq!(report.qid_proposed, 1);
            assert_eq!(sink.enrichment_updates.len(), 1);
            let (_, written_prov) = &sink.enrichment_updates[0];
            assert_eq!(written_prov & (0x3F << 36), qid_proposed_bit,
                "bits 36-41 must be flipped to qid_proposed (4)");
            let enrichment_proposals = sink
                .proposals
                .iter()
                .filter(|f| f.kind == "enrichment")
                .count();
            assert_eq!(enrichment_proposals, 1);
        }
    }

    // Bounded scan cap is honoured — more than QID_RETRY_SCAN_CAP
    // rows in the scan input → daemon processes at most QID_RETRY_SCAN_CAP.
    #[test]
    fn board14_r5_bounded_scan_cap_honoured() {
        let qid_pending_bit: i64 = 1 << 36;
        // Supply 100 pending drawers — more than the 64-row cap.
        let rows: Vec<QidPendingRow> = (0..100)
            .map(|i| pending_row(&format!("row-cap-{i}"), "", qid_pending_bit))
            .collect();
        let scan = MaintenanceScan {
            qid_pending_drawers: rows,
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(
            report.qid_retried, QID_RETRY_SCAN_CAP,
            "daemon must not process more than QID_RETRY_SCAN_CAP rows; got {}",
            report.qid_retried
        );
        assert_eq!(
            report.qid_retried,
            report.qid_resolved + report.qid_proposed + report.qid_still_pending
        );
        // Bounded cap honoured AND every processed row reached a terminal —
        // none durable-pending.
        assert_eq!(report.qid_still_pending, 0);
        assert_eq!(report.qid_proposed, QID_RETRY_SCAN_CAP);
    }

    // Diary entry includes QID telemetry fields.
    #[test]
    fn board14_r6_diary_entry_includes_qid_telemetry() {
        let qid_pending_bit: i64 = 1 << 36;
        let scan = MaintenanceScan {
            qid_pending_drawers: vec![
                pending_row("row-diary", "", qid_pending_bit),
            ],
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        let text = &report.diary_entry.entry;
        assert!(text.contains("qid-retried"), "diary must include qid-retried count");
        assert!(text.contains("qid-resolved"), "diary must include qid-resolved count");
        assert!(text.contains("qid-proposed"), "diary must include qid-proposed count");
        assert!(text.contains("qid-pending"), "diary must include qid-pending count");
    }

    // Completion gate: no censused inference outcome ends at a
    // durable-pending assertion. A mixed batch (one resolvable + several
    // unresolvable) drains entirely to terminals: resolved → qid_completed,
    // unresolved → qid_proposed (proposal filed). qid_still_pending stays 0.
    #[test]
    fn board14_r7_no_durable_pending_after_cycle() {
        let qid_pending_bit: i64 = 1 << 36;
        let scan = MaintenanceScan {
            qid_pending_drawers: vec![
                pending_row("row-resolvable", "mathematics", qid_pending_bit),
                pending_row("row-unknown-1", "", qid_pending_bit),
                pending_row("row-unknown-2", "zzzqxx novel token", qid_pending_bit),
            ],
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        assert_eq!(report.qid_retried, 3);
        // THE GATE: nothing left durable-pending.
        assert_eq!(report.qid_still_pending, 0, "no durable pending state allowed");
        // Every retried drawer reached a terminal.
        assert_eq!(report.qid_resolved + report.qid_proposed, 3);
        // Every drawer got exactly one enrichment-status write (to completed or
        // proposed); unresolved ones additionally got an enrichment proposal.
        assert_eq!(sink.enrichment_updates.len(), 3);
        let enrichment_proposals = sink
            .proposals
            .iter()
            .filter(|f| f.kind == "enrichment")
            .count();
        assert_eq!(enrichment_proposals, report.qid_proposed);
    }

    // ─── node-tree invariant verification ────────────────────────────

    // NI-1: no invariant rows → zero violations.
    #[test]
    fn ni1_empty_invariant_rows_zero_violations() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");
        assert_eq!(report.node_invariant_violations, 0);
        assert!(report.diary_entry.entry.contains("node-invariant-violations 0"));
    }

    // NI-2: empty parent_node_id triggers I-NT-3 violation.
    #[test]
    fn ni2_empty_parent_node_id_violation() {
        let scan = MaintenanceScan {
            node_invariant_rows: vec![
                NodeInvariantRow {
                    drawer_id: "d-ok".into(),
                    parent_node_id: "node-1".into(),
                },
                NodeInvariantRow {
                    drawer_id: "d-orphan".into(),
                    parent_node_id: "".into(),
                },
            ],
            ..MaintenanceScan::default()
        };
        let reader = FakeReader { scan };
        let mut sink = RecordingSink::default();
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");
        assert_eq!(report.node_invariant_violations, 1);
        assert!(report.diary_entry.entry.contains("node-invariant-violations 1"));
    }

    // ─── Performance-health duty ────────────────────────

    /// Fake duty that records call count and the watermark it received.
    struct FakeHealthDuty {
        call_count: usize,
        received_watermark_ms: i64,
        return_watermark_ms: i64,
    }
    impl FakeHealthDuty {
        fn new(return_watermark_ms: i64) -> Self {
            Self {
                call_count: 0,
                received_watermark_ms: 0,
                return_watermark_ms,
            }
        }
    }
    impl PerformanceHealthDuty for FakeHealthDuty {
        fn run_health_duty(
            &mut self,
            watermark_ms: i64,
            _now_epoch_secs: f64,
        ) -> Result<i64, Box<dyn std::error::Error>> {
            self.call_count += 1;
            self.received_watermark_ms = watermark_ms;
            Ok(self.return_watermark_ms)
        }
    }

    /// Fake duty that always fails.
    struct FakeFailingHealthDuty {
        call_count: usize,
    }
    impl PerformanceHealthDuty for FakeFailingHealthDuty {
        fn run_health_duty(
            &mut self,
            _watermark_ms: i64,
            _now_epoch_secs: f64,
        ) -> Result<i64, Box<dyn std::error::Error>> {
            self.call_count += 1;
            Err("fake duty error".into())
        }
    }

    #[test]
    fn scoped_cycle_defers_health_duty_without_duplicate_in_flight_work() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut daemon = MaintenanceDaemon::new(MaintenancePolicy::default())
            .with_duty(Box::new(FakeHealthDuty::new(123)));
        let report = daemon.run_cycle_scoped(1.0, &reader, &mut sink, MaintenanceCategories::ALL).expect("scoped maintenance cycle");
        assert!(report.health_duty_due);
        assert_eq!(daemon.daemon_state().performance_health_watermark_ms, 0);
        assert_eq!(daemon.daemon_state().last_performance_health_epoch_secs, None);
        let mut pending = daemon.take_due_health_duty(1.0).expect("due work");
        assert!(daemon.take_due_health_duty(1.0).is_none());
        let concurrent = daemon.run_cycle_scoped(2.0, &reader, &mut sink, MaintenanceCategories::ALL).expect("scoped maintenance cycle");
        assert!(!concurrent.health_duty_due);
        let watermark = pending.run();
        daemon.complete_health_duty(pending, watermark);
        assert_eq!(daemon.daemon_state().performance_health_watermark_ms, 123);
        assert_eq!(daemon.daemon_state().last_performance_health_epoch_secs, Some(1.0));
        assert!(!daemon.health_duty_is_due(2.0));
    }

    // Duty fires on the first cycle (last_performance_health_epoch_secs is None,
    // so always due). The diary entry is still written.
    #[test]
    fn a7_r1_duty_fires_on_first_cycle() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        // Box the fake duty and pass it via with_duty().
        let duty_raw = Box::new(FakeHealthDuty::new(1_000_000));
        // The daemon owns the duty after with_duty(), so call_count is not
        // observable here. The assertions below check the advanced watermark
        // and the diary entry instead.
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default())
            .with_duty(duty_raw);

        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        // Diary entry was written (the cycle ran to completion).
        assert_eq!(sink.diaries.len(), 1, "diary must be written even when duty runs");
        // The daemon advanced last_performance_health_epoch_secs to now.
        let state = d.daemon_state();
        assert_eq!(
            state.last_performance_health_epoch_secs,
            Some(1_000_000.0),
            "last_performance_health_epoch_secs must be set after first duty run"
        );
        // The watermark advanced to the return value from FakeHealthDuty (1_000_000).
        assert_eq!(
            state.performance_health_watermark_ms, 1_000_000,
            "watermark must advance to the duty's returned value"
        );
        // Cycle completed normally — report has at least one diary entry.
        let _ = report;
    }

    // Duty is NOT called when < 24 h have elapsed. Two cycles: first fires
    // duty, second (12 h later) does not.
    #[test]
    fn a7_r2_duty_skipped_when_not_due() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let duty_raw = Box::new(FakeHealthDuty::new(1_000_000));
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default())
            .with_duty(duty_raw);

        // First cycle at t=0 s: duty fires.
        let _ = d.run_cycle(0.0, &reader, &mut sink).expect("maintenance cycle");
        let state_after_first = d.daemon_state();
        assert_eq!(
            state_after_first.last_performance_health_epoch_secs,
            Some(0.0),
            "duty must have run on the first cycle"
        );

        // Second cycle at t = 12 h (< 24 h): duty must NOT fire.
        let twelve_hours: f64 = 12.0 * 3_600.0;
        let _ = d.run_cycle(twelve_hours, &reader, &mut sink).expect("maintenance cycle");
        let state_after_second = d.daemon_state();
        assert_eq!(
            state_after_second.last_performance_health_epoch_secs,
            Some(0.0), // unchanged — duty did not fire
            "last_performance_health_epoch_secs must NOT advance when duty is not due"
        );
        assert_eq!(
            state_after_second.performance_health_watermark_ms,
            1_000_000, // unchanged from first run
            "watermark must not change when duty is not due"
        );
    }

    // Duty failure does not abort the cycle. Diary is still written, report is
    // returned, watermark does NOT advance.
    #[test]
    fn a7_r3_duty_failure_does_not_abort_cycle() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let duty_raw = Box::new(FakeFailingHealthDuty { call_count: 0 });
        let mut d = MaintenanceDaemon::new(MaintenancePolicy::default())
            .with_duty(duty_raw);

        // run_cycle must return normally even though the duty throws.
        let report = d.run_cycle(1_000_000.0, &reader, &mut sink).expect("maintenance cycle");

        // Diary was written: cycle completed.
        assert_eq!(sink.diaries.len(), 1, "diary must be written even when duty fails");
        // Watermark did NOT advance (failure → no advance, so next cycle retries).
        let state = d.daemon_state();
        assert_eq!(
            state.performance_health_watermark_ms, 0,
            "watermark must not advance when duty fails"
        );
        // last_performance_health_epoch_secs also stays None (duty did not succeed).
        assert!(
            state.last_performance_health_epoch_secs.is_none(),
            "last_performance_health_epoch_secs must stay None when duty fails"
        );
        // Report has the correct cycle count (cycle completed normally).
        assert_eq!(report.audit_checked, true, "cycle ran to completion");
    }
}
