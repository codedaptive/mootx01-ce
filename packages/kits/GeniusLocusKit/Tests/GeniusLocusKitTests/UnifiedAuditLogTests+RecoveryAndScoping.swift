// UnifiedAuditLogTests+RecoveryAndScoping.swift
// UnifiedAuditLogTests: asOf reconstruction, recovery and tier scoping (suite declared in UnifiedAuditLogTests.swift).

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

extension UnifiedAuditLogTests {

    // MARK: - asOf reconstruction

    @Test
    func asOfReconstructionSpansBothTiers() {
        let t10 = HLC(physicalTime: 10, logicalCount: 0, nodeID: 1)
        let t20 = HLC(physicalTime: 20, logicalCount: 0, nodeID: 1)
        let t30 = HLC(physicalTime: 30, logicalCount: 0, nodeID: 1)

        let events = [
            makeEntry(tier: .locus, hlc: t10, row: rowA,
                       field: "adjective.state",
                       value: .bitmap(0b0001), verb: .capture),
            makeEntry(tier: .rag, hlc: t20, row: rowB,
                       field: "chunk.tokens",
                       value: .integer(100), verb: .capture),
            makeEntry(tier: .locus, hlc: t30, row: rowA,
                       field: "adjective.state",
                       value: .bitmap(0b0011), verb: .mutate),
        ]
        let log = UnifiedAuditLog(entries: events)

        // asOf t20: locus row visible at initial value, rag row visible
        // at its capture value, no mutate yet applied to locus.
        let asOf20 = AuditProjectionFold.project(log, asOf: t20)
        #expect(asOf20.row(tier: .locus, rowID: rowA)?.fields["adjective.state"] == .bitmap(0b0001))
        #expect(asOf20.row(tier: .rag, rowID: rowB)?.fields["chunk.tokens"] == .integer(100))

        // asOf t30: locus row visible at mutated value.
        let asOf30 = AuditProjectionFold.project(log, asOf: t30)
        #expect(asOf30.row(tier: .locus, rowID: rowA)?.fields["adjective.state"] == .bitmap(0b0011))

        // asOf at HLC zero: nothing visible yet.
        let asOfZero = AuditProjectionFold.project(log, asOf: .zero)
        #expect(asOfZero.isEmpty)
    }

    // MARK: - Recovery

    @Test
    func recoveryReproducesLiveProjection() {
        let events = [
            makeEntry(tier: .locus, time: 10, row: rowA, field: "f", value: .integer(1), verb: .capture),
            makeEntry(tier: .rag,   time: 15, row: rowB, field: "g", value: .integer(2), verb: .capture),
            makeEntry(tier: .locus, time: 20, row: rowA, field: "f", value: .integer(3), verb: .mutate),
            makeEntry(tier: .rag,   time: 25, row: rowB, field: "g", value: .integer(7), verb: .mutate),
        ]
        let log = UnifiedAuditLog(entries: events)
        let live = AuditProjectionFold.project(log)

        let result = AuditRecovery.rebuild(from: log)
        #expect(result.entriesReplayed == 4)
        #expect(result.rowsRebuilt == 2)
        #expect(result.locusRows == 1)
        #expect(result.ragRows == 1)
        #expect(result.projection == live)

        let divergence = AuditRecovery.verify(rebuilt: result.projection, against: live)
        #expect(divergence.isEmpty)
    }

    @Test
    func recoveryStreamingReplayMatchesBatch() {
        let events = [
            makeEntry(tier: .locus, time: 10, row: rowA, field: "f", value: .integer(1), verb: .capture),
            makeEntry(tier: .rag,   time: 20, row: rowB, field: "g", value: .integer(2), verb: .capture),
            makeEntry(tier: .locus, time: 30, row: rowA, field: "f", value: .integer(3), verb: .mutate),
        ]
        let batch = AuditRecovery.rebuild(from: UnifiedAuditLog(entries: events))
        let streamed = AuditRecovery.rebuildStreaming(from: events)
        #expect(streamed.projection == batch.projection)
    }

    @Test
    func recoveryAsOfReconstructsHistoricalState() {
        let t10 = HLC(physicalTime: 10, logicalCount: 0, nodeID: 1)
        let t30 = HLC(physicalTime: 30, logicalCount: 0, nodeID: 1)
        let events = [
            makeEntry(tier: .locus, hlc: t10, row: rowA, field: "f", value: .integer(1), verb: .capture),
            makeEntry(tier: .rag,   hlc: t30, row: rowB, field: "g", value: .integer(2), verb: .capture),
        ]
        let log = UnifiedAuditLog(entries: events)
        let asOfT20 = AuditRecovery.rebuild(from: log,
                                              asOf: HLC(physicalTime: 20,
                                                                 logicalCount: 0,
                                                                 nodeID: 1))
        #expect(asOfT20.entriesReplayed == 1)
        #expect(asOfT20.rowsRebuilt == 1)
        #expect(asOfT20.locusRows == 1)
        #expect(asOfT20.ragRows == 0)
    }

    @Test
    func withdrawAndExpungeAreStickyTombstones() {
        let events = [
            makeEntry(tier: .locus, time: 10, row: rowA, field: "f", value: .bitmap(1), verb: .capture),
            makeEntry(tier: .locus, time: 20, row: rowA, field: "f", value: .bitmap(2), verb: .withdraw),
            makeEntry(tier: .locus, time: 30, row: rowA, field: "f", value: .bitmap(3), verb: .expunge),
            makeEntry(tier: .locus, time: 40, row: rowA, field: "f", value: .bitmap(9), verb: .mutate),
        ]
        let p = AuditProjectionFold.project(UnifiedAuditLog(entries: events))
        let row = p.row(tier: .locus, rowID: rowA)
        #expect(row?.withdrawn ?? false)
        #expect(row?.expunged ?? false)
    }

    // MARK: - Tier scoping

    @Test
    func entriesByTierFiltering() {
        let events = [
            makeEntry(tier: .locus, time: 10, row: rowA, field: "f", value: .integer(1), verb: .capture),
            makeEntry(tier: .rag,   time: 20, row: rowB, field: "g", value: .integer(2), verb: .capture),
            makeEntry(tier: .locus, time: 30, row: rowA, field: "f", value: .integer(3), verb: .mutate),
        ]
        let log = UnifiedAuditLog(entries: events)
        #expect(log.entries(tier: .locus).count == 2)
        #expect(log.entries(tier: .rag).count == 1)
    }

    @Test
    func rowScopingHonorsTier() {
        // Pathological case: a LocusKit row and a CorpusKit row sharing
        // the same UUID. Projection must keep them disjoint.
        let shared = UUID(uuidString: "99999999-9999-9999-9999-999999999999")!
        let events = [
            makeEntry(tier: .locus, time: 10, row: shared, field: "f", value: .integer(1)),
            makeEntry(tier: .rag,   time: 20, row: shared, field: "g", value: .integer(2)),
        ]
        let p = AuditProjectionFold.project(UnifiedAuditLog(entries: events))
        #expect(p.count == 2)
        #expect(p.row(tier: .locus, rowID: shared) != nil)
        #expect(p.row(tier: .rag, rowID: shared) != nil)
    }
}
