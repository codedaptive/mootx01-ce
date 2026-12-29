// ProposalTests+StoreRoundTrip.swift
// The store round-trip and required lattice anchor tests of ProposalTests.

import Foundation
import Testing
@testable import LocusKit

extension ProposalTests {

    // MARK: - Store round-trip

    /// Persist + fetch every field, including a non-zero
    /// `operationalBitmap` and `candidateState`, through SQLite without
    /// truncation.
    @Test("addProposal + getProposal round-trip every field")
    func addGetRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let p = sampleProposal(
            candidateState: 0x1F,
            operationalBitmap: 0x3211,
            provenanceBitmap: 0xABCD
        )
        try await store.addProposal(p)
        let loaded = try await store.getProposal(id: p.id)
        #expect(loaded == p)
    }

    /// All four Int64 bitmap columns (candidateState + the three axis
    /// bitmaps) round-trip non-zero values byte-identically, with
    /// distinct bit regions per column so a swap in `proposalFromRow`
    /// surfaces immediately.
    @Test("all bitmap columns round-trip byte-identically at non-zero values")
    func bitmapsByteIdentical() async throws {
        let (store, url) = try await makeStore()
        let p = sampleProposal(
            candidateState: 0x1234,
            adjectiveBitmap: 0x0001,
            operationalBitmap: 0x3211,
            provenanceBitmap: 0xABCD
        )
        try await store.addProposal(p)
        let loaded = try await store.getProposal(id: p.id)
        #expect(loaded?.candidateState == 0x1234)
        #expect(loaded?.adjectiveBitmap == 0x0001)
        #expect(loaded?.operationalBitmap == 0x3211)
        #expect(loaded?.provenanceBitmap == 0xABCD)
    }

    /// The full lattice anchor (udcCode + optional enrichment) survives
    /// the round-trip.
    @Test("lattice anchor (all four fields) round-trips")
    func latticeAnchorRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let anchor = LatticeAnchor(
            udcCode: "547",
            udcFacets: "54",
            wikidataQID: "Q11351",
            wikidataQidsSecondary: "Q2329,Q11173"
        )
        let p = sampleProposal(latticeAnchor: anchor)
        try await store.addProposal(p)
        let loaded = try await store.getProposal(id: p.id)
        #expect(loaded?.latticeAnchor == anchor)
    }

    // MARK: - Lattice anchor required (absent → error)

    /// A proposal with an empty `udcCode` is rejected before insert with
    /// `LocusKitError.invalidContent` — the cookbook §2.7 (I-16)
    /// every-row-has-an-anchor requirement, enforced at the store the
    /// way the capture path enforces it in `Estate+capture.swift`.
    @Test("addProposal rejects an empty lattice anchor (cookbook §2.7)")
    func latticeAnchorRequired() async throws {
        let (store, url) = try await makeStore()
        let p = sampleProposal(latticeAnchor: LatticeAnchor(udcCode: ""))
        await #expect(throws: LocusKitError.self) {
            try await store.addProposal(p)
        }
        // The rejected proposal must not have landed.
        #expect(try await store.getProposal(id: p.id) == nil)
    }

    /// An empty `targetRowID` is allowed — a brand-new-object proposal
    /// (target object type `.noneBrandNew`) legitimately targets no
    /// existing row. Only the lattice anchor is required.
    @Test("addProposal allows an empty targetRowID (brand-new-object proposal)")
    func emptyTargetAllowed() async throws {
        let (store, url) = try await makeStore()
        let p = sampleProposal(
            targetRowID: "",
            operationalBitmap: Int64(ProposalTargetObjectType.noneBrandNew.rawValue) << 6
        )
        try await store.addProposal(p)
        #expect(try await store.getProposal(id: p.id) == p)
    }
}
