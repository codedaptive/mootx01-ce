import Foundation
import Testing
@testable import LocusKit

/// Conformance and persistence tests for the `Proposal` noun, cookbook §2.4
/// ("Proposal operational"), §2.7 (lattice anchor required on every row).
///
/// Three concerns:
///   1. Operational bitmap conformance — every §2.4 raw value and field
///      position, the way `OperationalBitmapConformanceTests` pins the
///      Drawer layout.
///   2. The adjective `state` accessor (cookbook §2.3 bits 0–5).
///   3. Store round-trip through `DrawerStore` — persist/fetch byte
///      identity, the required lattice anchor, and index resolution,
///      the way `KGFactStoreTests` exercises `kg_facts`.
///
/// This file holds the fixture helpers; the tests are in the
/// ProposalTests+<Part>.swift files beside it.
@Suite("ProposalTests", .scratchDirectory)
struct ProposalTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-proposal-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    func sampleProposal(
        id: String = "p1",
        targetRowID: String = "d1",
        justification: String? = "drift detected",
        candidateState: Int64 = 0,
        latticeAnchor: LatticeAnchor = .udc("547"),
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        filedAt: Date? = nil
    ) -> Proposal {
        Proposal(
            id: id,
            targetRowID: targetRowID,
            justification: justification,
            candidateState: candidateState,
            latticeAnchor: latticeAnchor,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap,
            provenanceBitmap: provenanceBitmap,
            filedAt: filedAt ?? t(1_700_000_000)
        )
    }
}
