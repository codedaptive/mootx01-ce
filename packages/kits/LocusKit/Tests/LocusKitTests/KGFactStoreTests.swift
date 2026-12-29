import Foundation
import SQLite3
import Testing
import SubstrateTypes
@testable import LocusKit

/// Persistence tests for `KGFact` in `DrawerStore`, per spec
/// `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` § 4.1. Mirrors the structure of
/// `DrawerStoreTests` and the `addTunnel`/`getTunnel`/`tunnelsFrom` pattern.
@Suite("KGFactStoreTests", .scratchDirectory)
struct KGFactStoreTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-kgfact-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    func sampleFact(
        id: String = "f1",
        subject: String = "drawer-42",
        predicate: String = "is_about",
        object: String = "organic_chemistry",
        sourceDrawerID: String = "d1",
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        filedAt: Date? = nil
    ) -> KGFact {
        KGFact(
            id: id,
            subject: subject,
            predicate: predicate,
            object: object,
            sourceDrawerID: TestStorage.tid(sourceDrawerID),
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap,
            provenanceBitmap: provenanceBitmap,
            filedAt: filedAt ?? t(1_700_000_000)
        )
    }
}
