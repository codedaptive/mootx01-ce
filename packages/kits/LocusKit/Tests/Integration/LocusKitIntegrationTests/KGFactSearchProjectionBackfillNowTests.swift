// Pins the passed now reaching the store opened by the projection backfill.
import Foundation
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct KGFactSearchProjectionBackfillNowTests {
    @Test(arguments: ["created_at", "last_modified"])
    func freshManifestUsesNow(key: String) async throws {
        let url = TestStorage.tempURL()
        _ = try await KGFactSearchProjectionBackfill.run(
            storage: TestStorage.sqlite(url),
            buildProjection: { s, _, _ in s },
            projectionVersion: "v-test",
            now: Date(timeIntervalSince1970: 1_790_000_000)
        )
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(try await store.getMeta(key: key) == "2026-09-21T14:13:20.000Z")
    }
}
