// MaintenanceDecision+Decide.swift
//
// `MaintenanceDecision.decide`, the pure decision over one cycle's
// pre-gathered inputs (MaintenanceDecision.swift has the why). Rust twin:
// maintenance_decision/decide.rs.

import Foundation

extension MaintenanceDecision {

    /// Decide one maintenance cycle over pre-gathered inputs (steps 0–4).
    ///
    /// - `audit`: the audit verdict when the chain was checked this cycle,
    ///   else `nil`. An invalid chain emits one audit-integrity decision.
    /// - `forbiddenDrawerIDs`: ids of drawers that hold the invariant I-3
    ///   forbidden combination (secret AND public); each emits one
    ///   discipline-violation decision.
    /// - `agedActive`: `(id, ageSeconds)` for live Cluster-A drawers other
    ///   than accepted ones; a row emits a
    ///   decay decision when `ageSeconds > decayWindowSeconds` (strict).
    /// - `agedTombstoned`: `(id, tombstoneAgeSeconds)` for tombstoned rows;
    ///   emits an expunge decision when `> tombstoneGraceSeconds` (strict).
    /// - `referenceDrift`: `(key, driftFraction)`; emits when
    ///   `driftFraction >= byReferenceDriftThreshold` (inclusive).
    /// - `alreadyProposedKeys`: keys proposed in a prior cycle (B-4).
    ///
    /// A crosser whose key is already proposed (in a prior cycle, or
    /// earlier this cycle) is suppressed and counted in
    /// `suppressedDuplicates` but still counted as a crosser in its
    /// category total — mirroring the actor's count-then-register order.
    public static func decide(
        audit: AuditVerdict?,
        forbiddenDrawerIDs: [String],
        agedActive: [AgedRow],
        decayWindowSeconds: Double,
        agedTombstoned: [AgedRow],
        tombstoneGraceSeconds: Double,
        referenceDrift: [DriftRow],
        byReferenceDriftThreshold: Float,
        alreadyProposedKeys: Set<String>
    ) -> Outcome {
        var emitted: [Decision] = []
        var suppressed = 0
        var proposed = alreadyProposedKeys

        // register(key:) — insert and report whether it was new. A key
        // already seen (prior cycle or earlier this cycle) is suppressed.
        func register(_ key: String) -> Bool {
            if proposed.contains(key) { return false }
            proposed.insert(key)
            return true
        }

        func consider(key: String, target: String, category: Category, detailValue: Float? = nil) {
            if register(key) {
                emitted.append(Decision(
                    key: key, target: target, category: category, detailValue: detailValue))
            } else {
                suppressed += 1
            }
        }

        // ── Step 0: audit-chain integrity ──────────────────────────────
        // Two independent alert conditions, checked separately so a cycle
        // that somehow trips both (a broken chain AND ingress rejections)
        // gets a proposal for each — they are different failure modes with
        // different remediation targets.
        if let audit {
            // (a) The walked chain itself broke (HLC reversal, or a
            // content-hash mismatch on an entry that somehow reached the
            // walk — defence in depth; ingress rejection normally prevents
            // this).
            if !audit.valid {
                let tag = brokenTag(audit.firstBrokenAtMillis)
                consider(
                    key: "audit_integrity|\(tag)",
                    target: "audit-break-\(tag)",
                    category: .auditIntegrity)
            }
            // (b) Entries were rejected at
            // ingress before they ever reached the walk, so `valid` alone
            // cannot surface this — content-hash-mismatched (tampered or
            // corrupted) data is present even though the chain itself
            // verifies clean. Keyed on the rejected count rather than a
            // fixed tag: a steady/unchanged count is suppressed like any
            // other B-4 duplicate (already alerted), but a NEW, larger
            // count (more tampering since the last alert) gets its own key
            // and proposes again.
            if audit.rejectedEntryCount > 0 {
                consider(
                    key: "audit_integrity_rejected|\(audit.rejectedEntryCount)",
                    target: "audit-rejected-\(audit.rejectedEntryCount)",
                    category: .auditIntegrity)
            }
        }

        // ── Step 1: forbidden-combination scan (invariant I-3) ─────────
        for id in forbiddenDrawerIDs {
            consider(key: "discipline|\(id)", target: id, category: .disciplineViolation)
        }

        // ── Step 2: decay-candidate scan (strict age > window) ─────────
        var decayCandidates = 0
        for row in agedActive where row.ageSeconds > decayWindowSeconds {
            decayCandidates += 1
            consider(key: "decay|\(row.id)", target: row.id, category: .decay)
        }

        // ── Step 3: tombstone/expunge scan (strict age > grace) ────────
        var tombstoneCandidates = 0
        for row in agedTombstoned where row.ageSeconds > tombstoneGraceSeconds {
            tombstoneCandidates += 1
            consider(key: "tombstone|\(row.id)", target: row.id, category: .tombstone)
        }

        // ── Step 4: byReference-validity scan (inclusive drift >= thresh)
        var byReferenceDrifts = 0
        for row in referenceDrift where row.driftFraction >= byReferenceDriftThreshold {
            byReferenceDrifts += 1
            consider(
                key: "byref|\(row.key)", target: row.key,
                category: .byReferenceDrift, detailValue: row.driftFraction)
        }

        return Outcome(
            emitted: emitted,
            suppressedDuplicates: suppressed,
            decayCandidates: decayCandidates,
            tombstoneCandidates: tombstoneCandidates,
            byReferenceDrifts: byReferenceDrifts,
            updatedProposedKeys: proposed)
    }
}
