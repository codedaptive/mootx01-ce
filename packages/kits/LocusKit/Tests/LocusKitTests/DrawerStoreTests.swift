import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("DrawerStoreTests", .scratchDirectory)
struct DrawerStoreTests {

    // MARK: - Test fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-store-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    func sampleDrawer(
        id: String = "d1",
        sourceFile: String? = nil,
        chunkIndex: Int? = nil,
        filedAt: Date? = nil
    ) -> Drawer {
        // operationalBitmap is 0 by default. Round-trip tests compare the constructed
        // struct against getDrawer() results; drawerValues stores operationalBitmap
        // as-is, so both sides agree at 0.
        Drawer(
            id: TestStorage.tid(id),
            content: "content-\(id)",
            parentNodeId: "test-parent",
            sourceFile: sourceFile,
            chunkIndex: chunkIndex,
            addedBy: "bilby",
            filedAt: filedAt ?? t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            operationalBitmap: 0
        )
    }
}
