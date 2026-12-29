// maintenance_decision/decide.rs
//
// The `decide` function.

use std::collections::BTreeSet;

use super::{Category, Decision, Outcome, broken_tag, Inputs};

/// Decide one maintenance cycle over pre-gathered inputs (steps 0-4).
///
/// Every forbidden-combination id is a candidate (no threshold).
/// Decay/tombstone use a strict `>` age comparison; byReference uses an
/// inclusive `>=` drift comparison. A crosser whose key
/// is already proposed (prior cycle or earlier this cycle) is suppressed
/// and counted in `suppressed_duplicates` but still counted as a crosser
/// in its category total (the count is taken before the key is registered).
pub fn decide(input: &Inputs) -> Outcome {
    let mut emitted: Vec<Decision> = Vec::new();
    let mut suppressed = 0usize;
    let mut proposed: BTreeSet<String> = input.already_proposed_keys.clone();

    // consider(): emit iff the key is new, else suppress. Insert-on-emit
    // gives both cross-cycle and within-cycle dedup. A free function (not a
    // closure) so it does not hold a long-lived borrow on the accumulators.
    fn consider(
        proposed: &mut BTreeSet<String>,
        emitted: &mut Vec<Decision>,
        suppressed: &mut usize,
        key: String,
        target: String,
        category: Category,
        detail_value: Option<f32>,
    ) {
        if proposed.contains(&key) {
            *suppressed += 1;
        } else {
            proposed.insert(key.clone());
            emitted.push(Decision {
                key,
                target,
                category,
                detail_value,
            });
        }
    }

    // Step 0: audit-chain integrity. Two independent alert conditions,
    // checked separately so a cycle that somehow trips both (a broken
    // chain AND ingress rejections) gets a proposal for each — they are
    // different failure modes with different remediation targets.
    if let Some(audit) = input.audit {
        // (a) The walked chain itself broke (HLC reversal, or a
        // content-hash mismatch on an entry that somehow reached the
        // walk — defence in depth; ingress rejection normally prevents
        // this).
        if !audit.valid {
            let tag = broken_tag(audit.first_broken_at_millis);
            consider(
                &mut proposed,
                &mut emitted,
                &mut suppressed,
                format!("audit_integrity|{tag}"),
                format!("audit-break-{tag}"),
                Category::AuditIntegrity,
                None,
            );
        }
        // (b) Entries were rejected at
        // ingress before they ever reached the walk, so `valid` alone
        // cannot surface this. Keyed on the rejected count rather than a
        // fixed tag: a steady/unchanged count is suppressed like any
        // other B-4 duplicate (already alerted), but a NEW, larger count
        // (more tampering since the last alert) gets its own key and
        // proposes again.
        if audit.rejected_entry_count > 0 {
            consider(
                &mut proposed,
                &mut emitted,
                &mut suppressed,
                format!("audit_integrity_rejected|{}", audit.rejected_entry_count),
                format!("audit-rejected-{}", audit.rejected_entry_count),
                Category::AuditIntegrity,
                None,
            );
        }
    }

    // Step 1: forbidden-combination scan (invariant I-3).
    for id in input.forbidden_drawer_ids {
        consider(
            &mut proposed,
            &mut emitted,
            &mut suppressed,
            format!("discipline|{id}"),
            id.clone(),
            Category::DisciplineViolation,
            None,
        );
    }

    // Step 2: decay-candidate scan (strict age > window).
    let mut decay_candidates = 0usize;
    for row in input.aged_active {
        if row.age_seconds > input.decay_window_seconds {
            decay_candidates += 1;
            consider(
                &mut proposed,
                &mut emitted,
                &mut suppressed,
                format!("decay|{}", row.id),
                row.id.clone(),
                Category::Decay,
                None,
            );
        }
    }

    // Step 3: tombstone/expunge scan (strict age > grace).
    let mut tombstone_candidates = 0usize;
    for row in input.aged_tombstoned {
        if row.age_seconds > input.tombstone_grace_seconds {
            tombstone_candidates += 1;
            consider(
                &mut proposed,
                &mut emitted,
                &mut suppressed,
                format!("tombstone|{}", row.id),
                row.id.clone(),
                Category::Tombstone,
                None,
            );
        }
    }

    // Step 4: byReference-validity scan (inclusive drift >= threshold).
    let mut by_reference_drifts = 0usize;
    for row in input.reference_drift {
        if row.drift_fraction >= input.by_reference_drift_threshold {
            by_reference_drifts += 1;
            consider(
                &mut proposed,
                &mut emitted,
                &mut suppressed,
                format!("byref|{}", row.key),
                row.key.clone(),
                Category::ByReferenceDrift,
                Some(row.drift_fraction),
            );
        }
    }

    Outcome {
        emitted,
        suppressed_duplicates: suppressed,
        decay_candidates,
        tombstone_candidates,
        by_reference_drifts,
        updated_proposed_keys: proposed,
    }
}
