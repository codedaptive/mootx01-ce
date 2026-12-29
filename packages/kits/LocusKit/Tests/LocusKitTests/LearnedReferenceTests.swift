import Foundation
import Testing
@testable import LocusKit

/// Conformance and persistence tests for the `LearnedReference` noun, arch spec §7.8.2,
/// and cookbook §2.4 ("LearnedReference operational"), §2.7 (lattice anchor required on
/// every row).
///
/// Two concerns:
///   1. Operational bitmap conformance — the §2.4 refresh_policy,
///      drift_severity, mode, and source axes, the way `AssociationTests`
///      pins the Association layout.
///   2. Store round-trip through `DrawerStore` — persist/fetch byte identity,
///      the required lattice anchor, and source-index resolution, the way
///      `AssociationTests` / `ProposalTests` exercise their tables.
@Suite("LearnedReferenceTests", .scratchDirectory)
struct LearnedReferenceTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-learnedref-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    func sampleReference(
        id: String = "lr1",
        sourceCatalogID: String = "catalog:docs",
        handle: String = "https://example.com/spec",
        latticeAnchor: LatticeAnchor = .udc("004"),
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        addedBy: String = "learner",
        filedAt: Date? = nil,
        tombstonedAt: Date? = nil,
        removedByBatch: String? = nil
    ) -> LearnedReference {
        LearnedReference(
            id: id,
            sourceCatalogID: sourceCatalogID,
            handle: handle,
            latticeAnchor: latticeAnchor,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap,
            provenanceBitmap: provenanceBitmap,
            addedBy: addedBy,
            filedAt: filedAt ?? t(1_700_000_000),
            tombstonedAt: tombstonedAt,
            removedByBatch: removedByBatch
        )
    }
}
