// UnifiedAuditLogTests+HashingAndConvergence.swift
// UnifiedAuditLogTests: SHA-256 vectors, entry ID determinism, G-Set properties and cross-tier convergence (suite declared in UnifiedAuditLogTests.swift).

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

    // MARK: - SHA-256 vector (FIPS 180-4)
    //
    // Guards the in-module SHA-256 against drift. The "abc" vector is
    // the FIPS 180-4 §B.1 published test value.
    @Test
    func sha256AbcVector() {
        let hash = UnifiedAuditSHA256.hash(Array("abc".utf8))
        let expected: [UInt8] = [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea,
            0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23,
            0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c,
            0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad,
        ]
        #expect(hash == expected)
    }

    @Test
    func sha256EmptyVector() {
        let hash = UnifiedAuditSHA256.hash([])
        let expected: [UInt8] = [
            0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14,
            0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9, 0x24,
            0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c,
            0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52, 0xb8, 0x55,
        ]
        #expect(hash == expected)
    }

    // MARK: - Entry ID determinism

    @Test
    func entryIDIsDeterministic() {
        let row = UUID(uuidString: "11111111-1111-1111-1111-111111111111")!
        let hlc = HLC(physicalTime: 1000, logicalCount: 0, nodeID: 7)
        let a = UnifiedAuditEntry(
            tier: .locus, hlc: hlc, verb: .capture, rowID: row,
            fieldPath: "adjective.state",
            beforeValue: .null,
            afterValue: .bitmap(0x01)
        )
        let b = UnifiedAuditEntry(
            tier: .locus, hlc: hlc, verb: .capture, rowID: row,
            fieldPath: "adjective.state",
            beforeValue: .null,
            afterValue: .bitmap(0x01)
        )
        #expect(a.id == b.id)
        #expect(a.id.count == 32)
    }

    @Test
    func entryIDDiffersWhenTierDiffers() {
        let row = UUID(uuidString: "22222222-2222-2222-2222-222222222222")!
        let hlc = HLC(physicalTime: 1000, logicalCount: 0, nodeID: 7)
        let locus = UnifiedAuditEntry(
            tier: .locus, hlc: hlc, verb: .capture, rowID: row,
            fieldPath: "adjective.state",
            beforeValue: .null, afterValue: .bitmap(0x01)
        )
        let rag = UnifiedAuditEntry(
            tier: .rag, hlc: hlc, verb: .capture, rowID: row,
            fieldPath: "adjective.state",
            beforeValue: .null, afterValue: .bitmap(0x01)
        )
        #expect(locus.id != rag.id)
    }

    // MARK: - G-Set CRDT properties

    @Test
    func addIsIdempotent() {
        var log = UnifiedAuditLog()
        let e = makeEntry(tier: .locus, time: 1, row: rowA, field: "f", value: .integer(1))
        log.add(e)
        log.add(e)
        log.add(e)
        #expect(log.count == 1)
    }

    @Test
    func mergeIsCommutativeAndIdempotent() {
        let e1 = makeEntry(tier: .locus, time: 1, row: rowA, field: "f", value: .integer(1))
        let e2 = makeEntry(tier: .rag,   time: 2, row: rowB, field: "g", value: .integer(2))
        let e3 = makeEntry(tier: .locus, time: 3, row: rowA, field: "f", value: .integer(3))
        var a = UnifiedAuditLog(entries: [e1, e2])
        let b = UnifiedAuditLog(entries: [e2, e3])
        var aPlusB = a
        aPlusB.merge(b)
        var bPlusA = b
        bPlusA.merge(a)
        #expect(aPlusB == bPlusA)
        // Idempotent: merging in the union of both does not grow either.
        a.merge(b)
        a.merge(b)
        #expect(a.count == 3)
    }

    // MARK: - Cross-tier convergence

    @Test
    func crossTierConvergence() {
        // Two replicas hold overlapping events from both tiers.
        // Replica 1: locus capture(rowA), rag capture(rowB), rag mutate(rowB)
        // Replica 2: locus capture(rowA) [same], locus mutate(rowA), rag capture(rowB) [same]
        // After union, both must project to identical state.
        let locusCapA = makeEntry(tier: .locus, time: 10, row: rowA,
                                    field: "adjective.state",
                                    value: .bitmap(0b0001), verb: .capture)
        let ragCapB = makeEntry(tier: .rag, time: 20, row: rowB,
                                  field: "chunk.tokens",
                                  value: .integer(512), verb: .capture)
        let ragMutB = makeEntry(tier: .rag, time: 30, row: rowB,
                                  field: "chunk.tokens",
                                  value: .integer(384), verb: .mutate)
        let locusMutA = makeEntry(tier: .locus, time: 25, row: rowA,
                                    field: "adjective.state",
                                    value: .bitmap(0b0011), verb: .mutate)

        var r1 = UnifiedAuditLog()
        r1.add(locusCapA); r1.add(ragCapB); r1.add(ragMutB)
        var r2 = UnifiedAuditLog()
        r2.add(locusCapA); r2.add(locusMutA); r2.add(ragCapB)

        r1.merge(r2)
        r2.merge(r1)

        let p1 = AuditProjectionFold.project(r1)
        let p2 = AuditProjectionFold.project(r2)
        #expect(p1 == p2)

        // Sanity check: post-fold state matches the latest per-field.
        let locusRow = p1.row(tier: .locus, rowID: rowA)
        #expect(locusRow != nil)
        #expect(locusRow?.fields["adjective.state"] == .bitmap(0b0011))
        #expect(locusRow?.lastVerb == .mutate)

        let ragRow = p1.row(tier: .rag, rowID: rowB)
        #expect(ragRow != nil)
        #expect(ragRow?.fields["chunk.tokens"] == .integer(384))
        #expect(ragRow?.lastVerb == .mutate)
    }

    @Test
    func projectionIndependentOfArrivalOrder() {
        // Add the same set of events in three different orders;
        // projection must be identical (cookbook §5.4).
        let events = [
            makeEntry(tier: .locus, time: 10, row: rowA, field: "f", value: .integer(1), verb: .capture),
            makeEntry(tier: .rag,   time: 20, row: rowB, field: "g", value: .integer(2), verb: .capture),
            makeEntry(tier: .locus, time: 30, row: rowA, field: "f", value: .integer(3), verb: .mutate),
            makeEntry(tier: .rag,   time: 40, row: rowB, field: "g", value: .integer(4), verb: .mutate),
        ]
        let p1 = AuditProjectionFold.project(UnifiedAuditLog(entries: events))
        let p2 = AuditProjectionFold.project(UnifiedAuditLog(entries: events.reversed()))
        let shuffled: [UnifiedAuditEntry] = [events[2], events[0], events[3], events[1]]
        let p3 = AuditProjectionFold.project(UnifiedAuditLog(entries: shuffled))
        #expect(p1 == p2)
        #expect(p2 == p3)
    }
}
