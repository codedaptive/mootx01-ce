import Foundation
import Testing
@testable import LocusKit

/// Conformance and persistence tests for the `Association` noun, per cookbook
/// §2.4 ("Association operational") and §2.7 (lattice anchor required on every
/// row). The store section mirrors the Rust suite case-for-case (conformance gate I-19).
///
/// Two concerns:
///   1. Operational bitmap conformance — the §2.4 signal-sources-seen
///      bitset, decay class, and arity, the way `ProposalTests` pins the
///      Proposal layout.
///   2. Store round-trip through `DrawerStore` — persist/fetch byte
///      identity, the required lattice anchor, and edge-index resolution,
///      the way `TunnelTests` / `ProposalTests` exercise their tables.
@Suite("AssociationTests", .scratchDirectory)
struct AssociationTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-association-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    func sampleAssociation(
        id: String = "a1",
        sourceWing: String = "wing-a",
        sourceRoom: String = "room-a",
        sourceDrawerId: String? = nil,
        targetWing: String = "wing-b",
        targetRoom: String = "room-b",
        targetDrawerId: String? = nil,
        label: String = "co-recalled",
        latticeAnchor: LatticeAnchor = .udc("547"),
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        addedBy: String = "dreaming",
        filedAt: Date? = nil
    ) -> Association {
        Association(
            id: id,
            sourceWing: sourceWing,
            sourceRoom: sourceRoom,
            sourceDrawerId: sourceDrawerId,
            targetWing: targetWing,
            targetRoom: targetRoom,
            targetDrawerId: targetDrawerId,
            label: label,
            latticeAnchor: latticeAnchor,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap,
            provenanceBitmap: provenanceBitmap,
            addedBy: addedBy,
            filedAt: filedAt ?? t(1_700_000_000)
        )
    }
}
