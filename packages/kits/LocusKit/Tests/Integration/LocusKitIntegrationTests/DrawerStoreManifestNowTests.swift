import Foundation
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct DrawerStoreManifestNowTests {
    @Test(arguments: ["created_at", "last_modified"])
    func freshManifestUsesNow(key: String) async throws {
        let store = try await DrawerStore(
            storage: TestStorage.sqlite(TestStorage.tempURL()),
            now: Date(timeIntervalSince1970: 1_700_000_000.5)
        )
        #expect(try await store.getMeta(key: key) == "2023-11-14T22:13:20.500Z")
    }

    @Test(arguments: ["created_at", "last_modified"])
    func reopeningPreservesManifestDates(key: String) async throws {
        let url = TestStorage.tempURL()
        do {
            _ = try await DrawerStore(
                storage: TestStorage.sqlite(url),
                now: Date(timeIntervalSince1970: 1_700_000_000.5)
            )
        }
        let reopened = try await DrawerStore(
            storage: TestStorage.sqlite(url),
            now: Date(timeIntervalSince1970: 1_800_000_000)
        )
        #expect(try await reopened.getMeta(key: key) == "2023-11-14T22:13:20.500Z")
    }

    @Test func topClockIsSeededFromNow() async throws {
        let store = try await DrawerStore(
            storage: TestStorage.sqlite(TestStorage.tempURL()),
            hlc: nil,
            now: Date(timeIntervalSince1970: 1_800_000_000)
        )
        let clock = await store.hlc
        #expect(try clock.stamp(now: 0).physicalTime == 1_800_000_000_000)
    }
}
