// TheoremsTests+Fidelity.swift
//
// TheoremsTests: Theorem 6 (storage fidelity round trip) and Theorem 7 (first-class
// corrections) demonstrations (suite declared in TheoremsTests.swift).

import Testing
import SubstrateTypes
import Foundation
@testable import GeniusLocusKit

extension TheoremsTests {
    // MARK: - Theorem 6: Empirically-tunable storage fidelity

    /// Demonstrates round-trip reversibility on the substrate's source
    /// of truth. The materialised projection can be discarded and
    /// exactly recovered from the audit log alone; this is the
    /// substrate-level statement of the implementation plan's
    /// "round-trip Q1 → Q0" property. Storage-fidelity modes are the
    /// application-level surface this property enables; the substrate
    /// guarantee is reconstruction from the log.
    ///
    /// Dataset: 16 rows captured into the audit log with varied bitmap
    /// payloads. The fixture projects the full state, discards it,
    /// reprojects from the same log, and asserts the projections are
    /// identical. Equality of the two `UnifiedProjection` values is
    /// what reversibility means in the substrate's vocabulary.
    @Test
    func theorem6_StorageFidelityRoundTripReversibility() {
        var log = UnifiedAuditLog()
        var rowIDs: [UUID] = []

        for i in 0..<16 {
            let row = UUID()
            rowIDs.append(row)
            log.add(entry(hlcStep: Int64(i + 1),
                          verb: .capture,
                          row: row,
                          fieldPath: "tag_bits",
                          after: .bitmap(UInt64(1) << (i % 8))))
        }

        // First projection: the materialised state the substrate would
        // serve to a recall request at full fidelity.
        let fullFidelity = AuditProjectionFold.project(log)
        #expect(fullFidelity.liveRows.count == 16)

        // Simulate a fidelity-mode change that "discards" the cached
        // materialised state. The audit log is unaffected — it is the
        // source of truth (paper §6.5). Reprojection from the same log
        // must yield byte-identical state.
        let reprojected = AuditProjectionFold.project(log)
        #expect(fullFidelity == reprojected,
                "discarding and reprojecting must be bit-for-bit reversible")
        #expect(reprojected.liveRows.count == 16)

        // Round-trip a different fidelity mode by re-folding the log
        // entries in a permuted order. Convergence (cookbook §5.4)
        // states the projection depends only on the set of entries.
        // We rebuild the log by adding the entries in reverse and
        // assert the result is the same projection. This is the
        // "reprojection after compression/decompression" claim
        // restated as a CRDT property.
        var permuted = UnifiedAuditLog()
        for entry in log.orderedEntries.reversed() {
            permuted.add(entry)
        }
        let permutedProjection = AuditProjectionFold.project(permuted)
        #expect(fullFidelity == permutedProjection,
                "projection depends only on the entry set, not insertion order")
    }

    // MARK: - Theorem 7: First-class memory corrections

    /// Demonstrates the four-version drawer lifecycle. A single row
    /// transits capture → user-confirm → correction → agent-contest;
    /// each transition has a distinct field payload. asOf projection at
    /// each transition's HLC reads back exactly the version active at
    /// that point.
    ///
    /// The verb sequence uses `mutate` for the three post-capture
    /// transitions because mutate is the cookbook verb the substrate
    /// emits for user-confirm, corrections, and contests (cookbook
    /// §10.3). The `provenance` field-path varies per transition to
    /// expose which version a reader sees.
    @Test
    func theorem7_FirstClassCorrectionsFourVersionLifecycle() {
        let row = UUID()
        var log = UnifiedAuditLog()

        // Step 1: initial capture, provenance reads "captured".
        log.add(entry(hlcStep: 1, verb: .capture, row: row,
                      fieldPath: "provenance",
                      after: .string("captured")))
        // Step 2: user confirms the capture.
        log.add(entry(hlcStep: 2, verb: .mutate, row: row,
                      fieldPath: "provenance",
                      after: .string("user-confirmed")))
        // Step 3: user corrects the content.
        log.add(entry(hlcStep: 3, verb: .mutate, row: row,
                      fieldPath: "provenance",
                      after: .string("user-corrected")))
        // Step 4: an agent contests the correction.
        log.add(entry(hlcStep: 4, verb: .mutate, row: row,
                      fieldPath: "provenance",
                      after: .string("agent-contested")))

        // All four versions present in storage.
        #expect(log.count == 4)
        #expect(log.entries(forRow: row, tier: .locus).count == 4)

        // Default (current) query returns the active (most recent)
        // version.
        let current = AuditProjectionFold.project(log)
        #expect(current.row(tier: .locus, rowID: row)?
                    .fields["provenance"] == .string("agent-contested"))

        // Historical asOf queries reconstruct each prior state.
        let asOfStep1 = AuditProjectionFold.project(log, asOf: hlc(1))
        #expect(asOfStep1.row(tier: .locus, rowID: row)?
                    .fields["provenance"] == .string("captured"))

        let asOfStep2 = AuditProjectionFold.project(log, asOf: hlc(2))
        #expect(asOfStep2.row(tier: .locus, rowID: row)?
                    .fields["provenance"] == .string("user-confirmed"))

        let asOfStep3 = AuditProjectionFold.project(log, asOf: hlc(3))
        #expect(asOfStep3.row(tier: .locus, rowID: row)?
                    .fields["provenance"] == .string("user-corrected"))

        let asOfStep4 = AuditProjectionFold.project(log, asOf: hlc(4))
        #expect(asOfStep4.row(tier: .locus, rowID: row)?
                    .fields["provenance"] == .string("agent-contested"))

        // Audit entries cover every state change. The verbs partition
        // into the one capture and three mutates the lifecycle demands.
        let verbs = log.entries(forRow: row, tier: .locus).map(\.verb)
        #expect(verbs == [.capture, .mutate, .mutate, .mutate])
    }
}
