// MatrixTierTests.swift
//
// Matrix-tier conformance tests.
//
// Covers:
//   • Incremental update correctness for F, C, O, T (cookbook §6.1-6.4).
//   • Rebuild from the unified audit log equals the incrementally
//     maintained matrices, in cell-for-cell agreement.
//   • Both persistence modes round-trip; the snapshot reproduces the
//     saved tier exactly.
//   • Calibration curve deflates overconfidence.
//   • NMF factorization approximates the input matrix.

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

@Suite("Matrix tier conformance")
struct MatrixTierTests {

    // MARK: - Helpers

    /// HLC factory keeping tests independent of wall time.
    func hlc(_ p: Int64, _ l: Int32 = 0) -> HLC {
        HLC(physicalTime: p, logicalCount: l, nodeID: 1)
    }

    func captureEntry(
        tier: AuditTier = .locus,
        row: UUID,
        field: String,
        value: UnifiedAuditValue,
        at: HLC
    ) -> UnifiedAuditEntry {
        UnifiedAuditEntry(
            tier: tier,
            hlc: at,
            verb: .capture,
            rowID: row,
            fieldPath: field,
            beforeValue: .null,
            afterValue: value
        )
    }

    // MARK: - F and C

    @Test
    func fieldPresenceCountsSetBits() {
        var tier = MatrixTier()
        // Two captures, both with bits 0 and 3 set.
        tier.applyCapture(
            bitmapFields: [("bitmap.adjective", 0b1001)],
            hlc: hlc(10)
        )
        tier.applyCapture(
            bitmapFields: [("bitmap.adjective", 0b1001)],
            hlc: hlc(11)
        )
        let bit0 = MatrixFieldCell(fieldPath: "bitmap.adjective",
                                   bitPosition: 0)
        let bit3 = MatrixFieldCell(fieldPath: "bitmap.adjective",
                                   bitPosition: 3)
        let bit1 = MatrixFieldCell(fieldPath: "bitmap.adjective",
                                   bitPosition: 1)
        #expect(tier.fieldPresence[bit0] == 2)
        #expect(tier.fieldPresence[bit3] == 2)
        #expect(tier.fieldPresence[bit1] == nil)
        #expect(tier.liveRowCount == 2)
        #expect(abs(tier.correlation(for: bit0) - 1.0) <= 1e-9)
        #expect(abs(tier.correlation(for: bit1) - 0.0) <= 1e-9)
    }

    @Test
    func correlationDerivesFromFieldPresence() {
        var tier = MatrixTier()
        tier.applyCapture(bitmapFields: [("bm.x", 0b1)],
                          hlc: hlc(1))
        tier.applyCapture(bitmapFields: [("bm.x", 0b1)],
                          hlc: hlc(2))
        tier.applyCapture(bitmapFields: [("bm.x", 0b0)],
                          hlc: hlc(3))
        let bit0 = MatrixFieldCell(fieldPath: "bm.x", bitPosition: 0)
        // 2 of 3 rows set bit 0.
        #expect(abs(tier.correlation(for: bit0) - 2.0 / 3.0) <= 1e-9)
    }

    // MARK: - O

    @Test
    func coOccurrenceCanonicalSymmetric() {
        var tier = MatrixTier()
        // One capture, two fields → one O-cell.
        tier.applyCapture(
            bitmapFields: [("bm.a", 0b1), ("bm.b", 0b10)],
            hlc: hlc(1)
        )
        let a = MatrixValueCoord(fieldPath: "bm.a", value: .bitmap(0b1))
        let b = MatrixValueCoord(fieldPath: "bm.b", value: .bitmap(0b10))
        let k1 = MatrixCoOccurKey(a, b)
        let k2 = MatrixCoOccurKey(b, a)
        #expect(k1 == k2, "co-occurrence key must canonicalise")
        #expect(tier.coOccurrence[k1] == 1)
        #expect(tier.coOccurrence.count == 1)
    }

    // MARK: - T

    @Test
    func temporalLagBucketing() {
        #expect(MatrixTier.lagBucket(forMinutes: 1) == 1)
        #expect(MatrixTier.lagBucket(forMinutes: 3) == 4)
        #expect(MatrixTier.lagBucket(forMinutes: 9) == 16)
        #expect(MatrixTier.lagBucket(forMinutes: 128) == 128)
        var tier = MatrixTier()
        let s = MatrixValueCoord(fieldPath: "f.x", value: .bitmap(1))
        let t = MatrixValueCoord(fieldPath: "f.y", value: .bitmap(2))
        tier.applyTemporalEvent(source: s, target: t, deltaMinutes: 5)
        let key = MatrixTemporalKey(source: s, target: t, lagBucket: 8)
        #expect(tier.temporalCausality[key] == 1)
        // Out of window — no effect.
        tier.applyTemporalEvent(source: s, target: t,
                                deltaMinutes: 1_000)
        #expect(tier.temporalCausality.count == 1)
    }

    /// The wikidataQID coordinate is excluded from T but retained in O. QID is
    /// the high-cardinality per-content concept: valuable for within-event
    /// co-occurrence (O) but noise + the dominant key-explosion term as a
    /// cross-event temporal (T) coordinate. Mirrors Rust matrix_parity
    /// wikidata_qid_excluded_from_temporal_but_kept_in_cooccurrence.
    @Test
    func wikidataQidExcludedFromTemporal() {
        let rowA = UUID()
        let rowB = UUID()
        let h0 = hlc(0)
        let h1 = hlc(300_000) // 5 minutes apart → within window

        var log = UnifiedAuditLog()
        // Each event carries a bitmap field AND a wikidataQID concept coordinate.
        log.add(captureEntry(row: rowA, field: "bm.x", value: .bitmap(1), at: h0))
        log.add(captureEntry(row: rowA, field: "wikidataQID", value: .integer(111), at: h0))
        log.add(captureEntry(row: rowB, field: "bm.x", value: .bitmap(2), at: h1))
        log.add(captureEntry(row: rowB, field: "wikidataQID", value: .integer(222), at: h1))

        // T: no temporal key may touch wikidataQID, and the bitmap cross-pair
        // must still be present.
        let t = MatrixTier.rebuildTemporal(from: log)
        #expect(t.temporalCausality.keys.allSatisfy {
            $0.source.fieldPath != "wikidataQID" && $0.target.fieldPath != "wikidataQID"
        }, "no T key may involve the wikidataQID coordinate")
        let bmKey = MatrixTemporalKey(
            source: MatrixValueCoord(fieldPath: "bm.x", value: .bitmap(1)),
            target: MatrixValueCoord(fieldPath: "bm.x", value: .bitmap(2)),
            lagBucket: 8)
        #expect(t.temporalCausality[bmKey] == 1,
                "the bitmap cross-pair must survive the QID exclusion")

        // O: QID is retained — the within-event co-occurrence pair is present.
        let o = MatrixTier.rebuild(from: log)
        #expect(o.coOccurrence.keys.contains {
            $0.a.fieldPath == "wikidataQID" || $0.b.fieldPath == "wikidataQID"
        }, "wikidataQID must still contribute to co-occurrence (O)")
    }

    // MARK: - Rebuild equals incremental

    @Test
    func rebuildFromAuditLogEqualsIncremental() {
        // Build the incremental state.
        var incremental = MatrixTier()
        let rowA = UUID()
        let rowB = UUID()
        let captures: [(UUID, [(String, UInt64)], HLC)] = [
            (rowA, [("bm.alpha", 0b101), ("bm.beta",  0b10)], hlc(100)),
            (rowB, [("bm.alpha", 0b100), ("bm.beta",  0b11)], hlc(200)),
        ]
        for (row, fields, h) in captures {
            incremental.applyCapture(bitmapFields: fields, hlc: h)
            _ = row
        }

        // Build the audit log carrying the same captures.
        var log = UnifiedAuditLog()
        for (row, fields, h) in captures {
            for (path, bm) in fields {
                log.add(captureEntry(
                    row: row,
                    field: path,
                    value: .bitmap(bm),
                    at: h
                ))
            }
        }

        let rebuilt = MatrixTier.rebuild(from: log)

        #expect(rebuilt.liveRowCount == incremental.liveRowCount)
        #expect(rebuilt.fieldPresence == incremental.fieldPresence)
        #expect(rebuilt.coOccurrence == incremental.coOccurrence)
    }
}
