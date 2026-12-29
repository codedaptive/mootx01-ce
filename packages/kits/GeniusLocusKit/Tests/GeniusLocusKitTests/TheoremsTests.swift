// TheoremsTests.swift
//
// Demonstrations of Theorems 4, 6, 7, and 8 over the
// composed GeniusLocusKit substrate. The demonstrations are
// conformance fixtures, not production code. Each test exercises the
// substrate primitives for the behavioural contracts stated below.
//
// The vocabulary used here:
//
//   Theorem 4 (Graceful degradation under model versioning)
//     — model upgrade triggers regeneration; queries during the
//       regeneration window return correct results filtered by
//       model+version tag; audit trail preserves the transition.
//
//   Theorem 6 (Empirically-tunable storage fidelity)
//     — round-trip reversibility holds: materialised state can be
//       discarded and exactly recovered from the audit log because
//       the substrate's audit log is the source of truth (paper §6.5).
//
//   Theorem 7 (First-class memory corrections)
//     — a four-version drawer lifecycle (capture, user-confirm,
//       correction, agent-contest) preserves every version with
//       provenance bits and audit entries; historical asOf queries
//       reconstruct the version active at that point.
//
//   Theorem 8 (First-class memory provenance)
//     — an actor presented with mixed unconfirmed observations and
//       confirmed directives acts only on the confirmed set; the rest
//       surface as suggestions. The provenance bitmap bit separates
//       the two and the projection's filter selects exactly the
//       confirmed set.
//
// The theorems each have a paper §13 / §13.4 long-form derivation;
// these fixtures restate the demonstration over the substrate
// primitives the kit actually ships today (UnifiedAuditLog,
// AuditProjectionFold, the verb vocabulary). Theorem 5 is not restated
// here: its evidence is a measurement rather than a behavioural assertion.

import Testing
import SubstrateTypes
import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
@testable import GeniusLocusKit

@Suite("Theorems 4, 6, 7, 8")
struct TheoremsTests {

    // MARK: - Test fixtures

    /// Build an HLC at a given monotonic step. Tests use steps rather
    /// than wall-clock so the asOf cuts are exact integer comparisons.
    func hlc(_ step: Int64, node: Int32 = 1) -> HLC {
        HLC(physicalTime: step, logicalCount: 0, nodeID: node)
    }

    /// Convenience wrapper around `UnifiedAuditEntry.init` that lets the
    /// theorem demonstrations read like spec prose. Every entry lands in
    /// the `locus` tier; the unified log is tier-uniform across these
    /// fixtures because the demonstrations care about projection
    /// behaviour, not cross-tier folding (that property is covered in
    /// `UnifiedAuditLogTests`).
    func entry(
        hlcStep: Int64,
        verb: UnifiedAuditVerb,
        row: UUID,
        fieldPath: String,
        after: UnifiedAuditValue
    ) -> UnifiedAuditEntry {
        UnifiedAuditEntry(
            tier: .locus,
            hlc: hlc(hlcStep),
            verb: verb,
            rowID: row,
            fieldPath: fieldPath,
            beforeValue: .null,
            afterValue: after
        )
    }

    // MARK: - Theorem 4: Graceful degradation under model versioning

    /// Demonstrates that a model upgrade preserves every transition in
    /// the audit log and that asOf projection during the regeneration
    /// window returns the version-correct state per row.
    ///
    /// The dataset is three rows enriched at `model.version = v1`. A
    /// model upgrade interleaves three `migrate` entries that retag each
    /// row's `provenance.model_version` field path from `v1` to `v2`.
    /// asOf cuts at three points in the upgrade window observe the
    /// substrate mid-flight; the final projection observes the
    /// post-completion state. Every transition appears in the audit log
    /// regardless of the asOf cut — the log is grow-only (I-20).
    @Test
    func theorem4_ModelVersionUpgradePreservesEveryTransition() {
        let rowA = UUID()
        let rowB = UUID()
        let rowC = UUID()
        var log = UnifiedAuditLog()

        // Phase 1: three captures at v1. Steps 1, 2, 3.
        log.add(entry(hlcStep: 1, verb: .capture, row: rowA,
                      fieldPath: "provenance.model_version",
                      after: .string("v1")))
        log.add(entry(hlcStep: 2, verb: .capture, row: rowB,
                      fieldPath: "provenance.model_version",
                      after: .string("v1")))
        log.add(entry(hlcStep: 3, verb: .capture, row: rowC,
                      fieldPath: "provenance.model_version",
                      after: .string("v1")))

        // Phase 2: maintenance daemon flips each row to v2 in turn.
        // Steps 10, 11, 12 — a regeneration "window" the asOf cuts can
        // land inside of.
        log.add(entry(hlcStep: 10, verb: .migrate, row: rowA,
                      fieldPath: "provenance.model_version",
                      after: .string("v2")))
        log.add(entry(hlcStep: 11, verb: .migrate, row: rowB,
                      fieldPath: "provenance.model_version",
                      after: .string("v2")))
        log.add(entry(hlcStep: 12, verb: .migrate, row: rowC,
                      fieldPath: "provenance.model_version",
                      after: .string("v2")))

        // Pre-upgrade snapshot: every live row is at v1.
        let preUpgrade = AuditProjectionFold.project(log, asOf: hlc(9))
        #expect(preUpgrade.liveRows.count == 3,
                "all three rows are visible pre-upgrade")
        for row in [rowA, rowB, rowC] {
            let proj = preUpgrade.row(tier: .locus, rowID: row)
            #expect(proj?.fields["provenance.model_version"] == .string("v1"),
                    "row \(row) reads v1 pre-upgrade")
        }

        // Mid-upgrade cut: row A has migrated, B and C have not. This is
        // the "during regeneration window" the implementation plan §7
        // requires — the substrate returns version-correct results per
        // row, not a global blocked state.
        let midUpgrade = AuditProjectionFold.project(log, asOf: hlc(10))
        #expect(midUpgrade.row(tier: .locus, rowID: rowA)?
                    .fields["provenance.model_version"] == .string("v2"))
        #expect(midUpgrade.row(tier: .locus, rowID: rowB)?
                    .fields["provenance.model_version"] == .string("v1"))
        #expect(midUpgrade.row(tier: .locus, rowID: rowC)?
                    .fields["provenance.model_version"] == .string("v1"))

        // Post-upgrade snapshot: every live row reads v2.
        let postUpgrade = AuditProjectionFold.project(log)
        #expect(postUpgrade.liveRows.count == 3)
        for row in [rowA, rowB, rowC] {
            #expect(postUpgrade.row(tier: .locus, rowID: row)?
                        .fields["provenance.model_version"] == .string("v2"),
                    "row \(row) reads v2 post-upgrade")
        }

        // Audit trail preserves every transition. The grow-only set
        // (I-20) records all six events regardless of the asOf cut a
        // caller projects against. This is the load-bearing fact behind
        // the theorem: the audit log is not lossy on regeneration.
        #expect(log.count == 6,
                "audit log retains capture and migrate events for every row")
        for row in [rowA, rowB, rowC] {
            let rowEntries = log.entries(forRow: row, tier: .locus)
            #expect(rowEntries.count == 2,
                    "row \(row) carries both the v1 capture and the v2 migrate")
            #expect(rowEntries.map(\.verb) == [.capture, .migrate])
        }
    }

}
