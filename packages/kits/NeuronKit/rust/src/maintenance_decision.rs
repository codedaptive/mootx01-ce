//! The deterministic DECISION CORE of the maintenance daemon's cycle
//! (NEURONKIT_SPEC § 4 I-3, § 5 B-4 and B-4a; steps 0-4).
//!
//! The maintenance daemon owns the async seam reads, the GLK-owned
//! `AuditChainVerifier.verify` call, the `now`-relative age subtractions,
//! the proposal emission, and the per-category `ProposeFrame` +
//! justification construction. This module owns only the DECISIONS that
//! need no substrate type: the five scan-category KEY FORMATS, the SCAN
//! ORDERING into one emission list, the threshold predicates (decay/tombstone
//! strict `>`; byReference `>=`), the crosser COUNTS, and the B-4 idempotency
//! dedup.
//!
//! The seam I/O and the bitmap / audit-verify reads are estate-bound and live
//! outside this module. The decision logic is pure, so it is conformance-gated
//! on its own.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod category;
mod decision;
mod audit_verdict;
mod aged_row;
mod drift_row;
mod outcome;
mod broken_tag;
mod inputs;
mod decide;

pub use category::Category;
pub use decision::Decision;
pub use audit_verdict::AuditVerdict;
pub use aged_row::AgedRow;
pub use drift_row::DriftRow;
pub use outcome::Outcome;
pub use broken_tag::broken_tag;
pub use inputs::Inputs;
pub use decide::decide;

#[cfg(test)]
use std::collections::BTreeSet;

#[cfg(test)]
mod tests {
    use super::*;

    fn aged(id: &str, age: f64) -> AgedRow {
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

    // A cycle with one crosser in every scan category: four proposals, one
    // per category, in scan order.
    fn full_inputs<'a>(
        forbidden: &'a [String],
        active: &'a [AgedRow],
        tombstoned: &'a [AgedRow],
        refs: &'a [DriftRow],
        seen: &'a BTreeSet<String>,
    ) -> Inputs<'a> {
        Inputs {
            audit: Some(AuditVerdict {
                valid: true,
                first_broken_at_millis: None,
                rejected_entry_count: 0,
            }),
            forbidden_drawer_ids: forbidden,
            aged_active: active,
            decay_window_seconds: 2_592_000.0,
            aged_tombstoned: tombstoned,
            tombstone_grace_seconds: 604_800.0,
            reference_drift: refs,
            by_reference_drift_threshold: 0.25,
            already_proposed_keys: seen,
        }
    }

    // MD-1: all four scan categories emit, in scan order; a valid audit
    // chain adds no audit proposal.
    #[test]
    fn md1_all_four_categories_emit_in_order() {
        let forbidden = vec!["d-forbidden".to_string()];
        let active = vec![aged("d-old", 3_000_000.0), aged("d-forbidden", 1.0)];
        let tombstoned = vec![aged("d-tomb", 700_000.0)];
        let refs = vec![drift("ref-1", 0.5)];
        let seen = BTreeSet::new();
        let out = decide(&full_inputs(&forbidden, &active, &tombstoned, &refs, &seen));

        assert_eq!(out.emitted.len(), 4, "one proposal per scan category");
        assert_eq!(out.decay_candidates, 1);
        assert_eq!(out.tombstone_candidates, 1);
        assert_eq!(out.by_reference_drifts, 1);
        // Scan order: forbidden, decay, tombstone, byref (no audit decision
        // because the chain is valid).
        let cats: Vec<Category> = out.emitted.iter().map(|d| d.category).collect();
        assert_eq!(
            cats,
            vec![
                Category::DisciplineViolation,
                Category::Decay,
                Category::Tombstone,
                Category::ByReferenceDrift,
            ]
        );
        // The drift category carries its fraction; the others carry none.
        let ref_d = out
            .emitted
            .iter()
            .find(|d| d.category == Category::ByReferenceDrift)
            .unwrap();
        assert_eq!(ref_d.detail_value, Some(0.5));
        assert_eq!(ref_d.key, "byref|ref-1");
        // The forbidden id is one discipline-violation decision keyed
        // `discipline|<id>`; a second decide over the updated keys emits
        // nothing and counts it suppressed (B-4).
        assert_eq!(
            out.emitted[0],
            Decision {
                key: "discipline|d-forbidden".to_string(),
                target: "d-forbidden".to_string(),
                category: Category::DisciplineViolation,
                detail_value: None,
            }
        );
        let no_aged: Vec<AgedRow> = vec![];
        let no_drift: Vec<DriftRow> = vec![];
        let second = decide(&full_inputs(
            &forbidden,
            &no_aged,
            &no_aged,
            &no_drift,
            &out.updated_proposed_keys,
        ));
        assert!(second.emitted.is_empty(), "already-proposed violation suppressed");
        assert_eq!(second.suppressed_duplicates, 1);
    }

    // MD-2: a tampered audit chain emits exactly the audit-integrity
    // decision; target is audit-break-<millis>.
    #[test]
    fn md2_tampered_audit_emits_integrity_decision() {
        let no_ids: Vec<String> = vec![];
        let no_aged: Vec<AgedRow> = vec![];
        let no_drift: Vec<DriftRow> = vec![];
        let seen = BTreeSet::new();
        let input = Inputs {
            audit: Some(AuditVerdict {
                valid: false,
                first_broken_at_millis: Some(2000),
                rejected_entry_count: 0,
            }),
            forbidden_drawer_ids: &no_ids,
            aged_active: &no_aged,
            decay_window_seconds: 2_592_000.0,
            aged_tombstoned: &no_aged,
            tombstone_grace_seconds: 604_800.0,
            reference_drift: &no_drift,
            by_reference_drift_threshold: 0.25,
            already_proposed_keys: &seen,
        };
        let out = decide(&input);
        assert_eq!(out.emitted.len(), 1, "exactly the audit-integrity proposal");
        let d = &out.emitted[0];
        assert_eq!(d.category, Category::AuditIntegrity);
        assert_eq!(d.target, "audit-break-2000");
        assert_eq!(d.key, "audit_integrity|2000");
    }

    // MD-2b: a valid chain (ingress
    // already rejected the tampered entries, so the walk itself is clean)
    // still emits an audit-integrity decision when rejected_entry_count > 0,
    // keyed distinctly from the broken-chain case.
    #[test]
    fn md2b_valid_chain_with_rejections_emits_integrity_decision() {
        let no_ids: Vec<String> = vec![];
        let no_aged: Vec<AgedRow> = vec![];
        let no_drift: Vec<DriftRow> = vec![];
        let seen = BTreeSet::new();
        let input = Inputs {
            audit: Some(AuditVerdict {
                valid: true,
                first_broken_at_millis: None,
                rejected_entry_count: 1,
            }),
            forbidden_drawer_ids: &no_ids,
            aged_active: &no_aged,
            decay_window_seconds: 2_592_000.0,
            aged_tombstoned: &no_aged,
            tombstone_grace_seconds: 604_800.0,
            reference_drift: &no_drift,
            by_reference_drift_threshold: 0.25,
            already_proposed_keys: &seen,
        };
        let out = decide(&input);
        assert_eq!(out.emitted.len(), 1, "exactly the ingress-rejection integrity proposal");
        let d = &out.emitted[0];
        assert_eq!(d.category, Category::AuditIntegrity);
        assert_eq!(d.target, "audit-rejected-1");
        assert_eq!(d.key, "audit_integrity_rejected|1");
    }

    // MD-2c: a second cycle with the SAME rejected count is suppressed as a
    // B-4 duplicate (already alerted); a cycle with a LARGER count proposes
    // again under a new key.
    #[test]
    fn md2c_same_rejected_count_suppressed_larger_count_proposes_again() {
        let no_ids: Vec<String> = vec![];
        let no_aged: Vec<AgedRow> = vec![];
        let no_drift: Vec<DriftRow> = vec![];
        let seen = BTreeSet::new();
        let first = decide(&Inputs {
            audit: Some(AuditVerdict { valid: true, first_broken_at_millis: None, rejected_entry_count: 1 }),
            forbidden_drawer_ids: &no_ids,
            aged_active: &no_aged,
            decay_window_seconds: 2_592_000.0,
            aged_tombstoned: &no_aged,
            tombstone_grace_seconds: 604_800.0,
            reference_drift: &no_drift,
            by_reference_drift_threshold: 0.25,
            already_proposed_keys: &seen,
        });
        assert_eq!(first.emitted.len(), 1);

        let second = decide(&Inputs {
            audit: Some(AuditVerdict { valid: true, first_broken_at_millis: None, rejected_entry_count: 1 }),
            forbidden_drawer_ids: &no_ids,
            aged_active: &no_aged,
            decay_window_seconds: 2_592_000.0,
            aged_tombstoned: &no_aged,
            tombstone_grace_seconds: 604_800.0,
            reference_drift: &no_drift,
            by_reference_drift_threshold: 0.25,
            already_proposed_keys: &first.updated_proposed_keys,
        });
        assert_eq!(second.emitted.len(), 0, "identical rejected count already alerted");
        assert_eq!(second.suppressed_duplicates, 1);

        let third = decide(&Inputs {
            audit: Some(AuditVerdict { valid: true, first_broken_at_millis: None, rejected_entry_count: 2 }),
            forbidden_drawer_ids: &no_ids,
            aged_active: &no_aged,
            decay_window_seconds: 2_592_000.0,
            aged_tombstoned: &no_aged,
            tombstone_grace_seconds: 604_800.0,
            reference_drift: &no_drift,
            by_reference_drift_threshold: 0.25,
            already_proposed_keys: &second.updated_proposed_keys,
        });
        assert_eq!(third.emitted.len(), 1, "a larger rejected count is a new, unsuppressed alert");
        assert_eq!(third.emitted[0].key, "audit_integrity_rejected|2");
    }

    // MD-3: a clean chain proposes nothing for the audit category, and no
    // forbidden ids propose no discipline violation.
    #[test]
    fn md3_clean_audit_proposes_nothing() {
        let no_ids: Vec<String> = vec![];
        let no_aged: Vec<AgedRow> = vec![];
        let no_drift: Vec<DriftRow> = vec![];
        let seen = BTreeSet::new();
        let out = decide(&full_inputs(&no_ids, &no_aged, &no_aged, &no_drift, &seen));
        assert_eq!(
            out.emitted.len(),
            0,
            "clean chain, no crossers, proposes nothing"
        );
    }

    // MD-4: a second cycle over unchanged state proposes nothing new — all
    // four are suppressed by the B-4 idempotency memory.
    #[test]
    fn md4_second_cycle_suppresses_all() {
        let forbidden = vec!["d-forbidden".to_string()];
        let active = vec![aged("d-old", 3_000_000.0), aged("d-forbidden", 1.0)];
        let tombstoned = vec![aged("d-tomb", 700_000.0)];
        let refs = vec![drift("ref-1", 0.5)];
        let seen = BTreeSet::new();
        let first = decide(&full_inputs(&forbidden, &active, &tombstoned, &refs, &seen));
        assert_eq!(first.emitted.len(), 4);

        let second = decide(&full_inputs(
            &forbidden,
            &active,
            &tombstoned,
            &refs,
            &first.updated_proposed_keys,
        ));
        assert_eq!(
            second.emitted.len(),
            0,
            "already-proposed candidates suppressed"
        );
        assert_eq!(second.suppressed_duplicates, 4);
        // Counts still report the crossers even when all were suppressed.
        assert_eq!(second.decay_candidates, 1);
        assert_eq!(second.by_reference_drifts, 1);
    }

    // MD-5: the decay/tombstone gate is STRICT `>` — a row exactly at the
    // window is not a candidate; drift gate is INCLUSIVE `>=` — a row
    // exactly at the threshold is.
    #[test]
    fn md5_boundary_strictness() {
        let no_ids: Vec<String> = vec![];
        let at_window = vec![aged("d", 2_592_000.0)]; // exactly the window
        let no_aged: Vec<AgedRow> = vec![];
        let at_thresh = vec![drift("s", 0.25)]; // exactly the threshold
        let no_drift: Vec<DriftRow> = vec![];
        let seen = BTreeSet::new();

        let decay = decide(&full_inputs(&no_ids, &at_window, &no_aged, &no_drift, &seen));
        assert_eq!(
            decay.decay_candidates, 0,
            "strict > excludes the exact window"
        );

        let byref = decide(&full_inputs(&no_ids, &no_aged, &no_aged, &at_thresh, &seen));
        assert_eq!(
            byref.by_reference_drifts, 1,
            "inclusive >= includes the exact threshold"
        );
    }
}
