// Pins the passed now reaching the store opened to count drawers.
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKitEstateFixture

@Suite(.scratchDirectory)
struct TwentyRowEstateFixtureDrawerCountNowTests {
    @Test(arguments: ["created_at", "last_modified"])
    func freshManifestUsesNow(key: String) async throws {
        let url = TestScratch.directory.appendingPathComponent("fresh.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
        let count = try await TwentyRowEstateFixture.drawerCount(
            of: configuration, now: Date(timeIntervalSince1970: 1_790_000_000)
        )
        #expect(count == 0)
        let reopenConfiguration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
        let store = try await DrawerStore(
            storage: try SQLiteStorage(configuration: reopenConfiguration), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(try await store.getMeta(key: key) == "2026-09-21T14:13:20.000Z")
    }
}
