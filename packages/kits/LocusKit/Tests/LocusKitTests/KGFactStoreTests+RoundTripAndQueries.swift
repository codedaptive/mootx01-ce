// KGFactStoreTests+RoundTripAndQueries.swift
// KGFactStoreTests: round-trip, the per-drawer query and its order, a miss, and bitmap fidelity.

import Foundation
import SQLite3
import Testing
import SubstrateTypes
@testable import LocusKit

extension KGFactStoreTests {
    // MARK: - Round-trip

    /// Round-trip every field including a non-zero `operationalBitmap` of
    /// `0x3211`, which sets bits 0, 4, 9, 12 and 13: extractor `.foundationModel`
    /// (raw 1, bits 0-3), assertion `.inferred` (raw 1, bits 4-6), specificity
    /// `.specific` (raw 4, bits 7-9), confidence band `.high` (raw 4, bits 10-12)
    /// and `isCanonical` (bit 13). It exercises the full Int64 round-trip through
    /// SQLite without truncation.
    @Test("addKGFact + getKGFact round-trip every field including operationalBitmap 0x3211")
    func addGetKGFactRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let f = sampleFact(operationalBitmap: 0x3211)
        try await store.addKGFact(f)
        let loaded = try await store.getKGFact(id: f.id)
        #expect(loaded == f)
    }

    // MARK: - Per-drawer query

    /// `kgFacts(forDrawerID:)` filters to the requested source and
    /// returns only facts in the declared RowState Cluster-A set —
    /// `DeclaredStateRaws.currentlyBelieved` (raws 0-3) applied to `adjectiveBitmap & 0x3F`.
    @Test("kgFacts(forDrawerID:) returns only facts for the requested drawer")
    func kgFactsForDrawerFilters() async throws {
        let (store, url) = try await makeStore()
        try await store.addKGFact(sampleFact(id: "f-a", sourceDrawerID: "d1", filedAt: t(1)))
        try await store.addKGFact(sampleFact(id: "f-b", sourceDrawerID: "d1", filedAt: t(2)))
        try await store.addKGFact(sampleFact(id: "f-c", sourceDrawerID: "d2", filedAt: t(3)))
        let d1 = try await store.kgFacts(forDrawerID: TestStorage.tid("d1"))
        let d2 = try await store.kgFacts(forDrawerID: TestStorage.tid("d2"))
        #expect(d1.count == 2)
        #expect(d2.count == 1)
        #expect(Set(d1.map(\.id)) == ["f-a", "f-b"])
        #expect(d2.map(\.id) == ["f-c"])
    }

    // MARK: - Ordering

    /// Results from `kgFacts(forDrawerID:)` are sorted by `filedAt`
    /// ascending — the retrieval layer threads them chronologically
    /// into rung 1.5 readers, so the order is part of the contract.
    @Test("kgFacts(forDrawerID:) orders results by filedAt ASC")
    func kgFactsOrderedAsc() async throws {
        let (store, url) = try await makeStore()
        try await store.addKGFact(sampleFact(id: "f-late", filedAt: t(300)))
        try await store.addKGFact(sampleFact(id: "f-early", filedAt: t(100)))
        try await store.addKGFact(sampleFact(id: "f-mid", filedAt: t(200)))
        let result = try await store.kgFacts(forDrawerID: TestStorage.tid("d1"))
        #expect(result.map(\.id) == ["f-early", "f-mid", "f-late"])
    }

    // MARK: - Miss

    /// `getKGFact` returns nil for an absent id — a routine query
    /// miss, not an error, mirroring `getDrawer` and `getTunnel`.
    @Test("getKGFact returns nil for missing id")
    func getKGFactMiss() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getKGFact(id: "no-such-fact") == nil)
    }

    // MARK: - Bitmap fidelity

    /// All three Int64 bitmap columns round-trip non-zero values
    /// without sign extension or truncation. The values are picked to
    /// exercise distinct bit regions per column so a swap or off-by-
    /// one in `kgFactFromRow` would surface immediately. The adjective
    /// is one `addKGFact` files: state 19, restricted (32 << 6), public
    /// (32 << 12), trust proposed (5 << 18), and bit 40 above the access
    /// fields.
    @Test("all three bitmaps round-trip at non-zero values")
    func bitmapsRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let f = sampleFact(
            adjectiveBitmap: 0x100_0016_0813,
            operationalBitmap: 0x3211,
            provenanceBitmap: 0xABCD
        )
        try await store.addKGFact(f)
        let loaded = try await store.getKGFact(id: f.id)
        #expect(loaded?.adjectiveBitmap == 0x100_0016_0813)
        #expect(loaded?.operationalBitmap == 0x3211)
        #expect(loaded?.provenanceBitmap == 0xABCD)
    }
}
