import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

/// A source re-grade reaches its facts (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE).
/// A change to any access field of a source drawer (sensitivity, exportability
/// or trust, adjective bits 6-23) re-derives those fields on every active,
/// pending or contested fact whose evidence is that source, with one audit
/// event per fact; the same happens on a device that receives the re-graded
/// drawer from a peer. A tightening also contests the source's accepted facts
/// it reaches, with a demotion event each, and a relaxation never touches them
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts). The inbound
/// seam refuses a sensitivity raw between the four tiers (LOCUSKIT_SPEC §
/// FACT_SOURCE_REGRADE, Receiver, Refusals). A re-grade never lowers a fact
/// below its floor: the fields this device filed it stricter than its source
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor), every other field following
/// the source both ways; an arrival's floor converges with the sender's
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Arrived); the facts a floor
/// holds up are counted (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Count); and the
/// upgrade repair raises laxer facts and re-derives recorded floors once, and
/// marks the stored floor of a fact whose source is empty or names no drawer
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
@Suite("A source re-grade re-derives its facts' access bits", .scratchDirectory)
struct FactSourceRegradeTests {
    let filedAt = Date(timeIntervalSince1970: 1_790_000_000)
    /// Operational bits a re-grade must never touch: review bit 15 (provisional)
    /// and an extraction axis.
    let reviewBits: Int64 = KGFact.provisionalMask | (6 << 10)

    struct Fixture {
        let estate: Estate
        let storage: any Storage
        let url: URL
        let source: Drawer
        let other: Drawer
    }

    /// One estate, a source and another drawer, and six facts:
    /// `f-active`, `f-review` (bit 15), `f-pending` (state raw 1) and
    /// `f-contested` (state raw 2) of the source; `f-withdrawn` (state raw 18)
    /// of the source; `f-other` of the other drawer. Each fact carries its
    /// drawer's adjective bitmap as filed.
    func fixture() async throws -> Fixture {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        // The open seeds the estate clock one second after `filedAt`: the
        // tests read the capture's stamp as later than the facts' filing time.
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: filedAt.addingTimeInterval(1))
        func capture(_ content: String) async throws -> Drawer {
            try await estate.capture(CaptureFrame(content: content, channel: .typed, room: "regrade",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent", embeddingModelID: "minilm-v6"), now: filedAt)
        }
        let source = try await capture("Jacke works at Kohler.")
        let other = try await capture("Maya lives in Lyon.")
        func add(_ id: String, _ drawer: Drawer, state: Int64 = 0, operational: Int64 = 0) async throws {
            try await estate.store.addKGFact(KGFact(id: id, subject: "s", predicate: "p", object: id,
                sourceDrawerID: drawer.id, adjectiveBitmap: (drawer.adjectiveBitmap & ~63) | state,
                operationalBitmap: operational, filedAt: filedAt))
        }
        try await add(Self.active, source)
        try await add(Self.review, source, operational: reviewBits)
        try await add(Self.pending, source, state: Int64(RowState.pending.rawValue))
        try await add(Self.contested, source, state: Int64(RowState.contested.rawValue))
        try await add(Self.withdrawn, source, state: Int64(RowState.withdrawn.rawValue))
        try await add(Self.otherFact, other)
        return Fixture(estate: estate, storage: storage, url: url, source: source, other: other)
    }

    static let active = "00000000-0000-4000-8000-00000000f001"
    private static let review = "00000000-0000-4000-8000-00000000f002"
    private static let contested = "00000000-0000-4000-8000-00000000f003"
    static let withdrawn = "00000000-0000-4000-8000-00000000f004"
    static let otherFact = "00000000-0000-4000-8000-00000000f005"
    private static let pending = "00000000-0000-4000-8000-00000000f00d"
    static let regraded = [active, review, pending, contested]
    static let untouched = [withdrawn, otherFact]

    static let acceptedID = "00000000-0000-4000-8000-00000000f006"

    static let secretID = "00000000-0000-4000-8000-00000000f010"

    /// A drawer ID no drawer holds: a fact naming it has an absent source.
    static let absentDrawer = "00000000-0000-4000-8000-00000000d0ff"
}
