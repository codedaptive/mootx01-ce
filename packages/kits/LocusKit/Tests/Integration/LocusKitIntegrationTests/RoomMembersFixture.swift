// codechi:test integration
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

struct RoomMembersFixture {
    let estate: Estate
    let storage: RoomRecordingStorage
    let log: RoomQueryLog

    static func make() async throws -> Self {
        let log = RoomQueryLog()
        let storage = RoomRecordingStorage(base: try TestStorage.sqliteThrowing(TestStorage.tempURL()), log: log)
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "test"), now: TestInstant.now)
        return Self(estate: estate, storage: storage, log: log)
    }

    func capture(_ content: String, room: String = "study", now: Date = TestInstant.now) async throws -> Drawer {
        var frame = CaptureFrame(content: content, channel: .typed, room: room,
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test", embeddingModelID: "test-v1")
        frame.wing = "w"
        return try await estate.capture(frame, now: now)
    }

    func update(_ id: String, _ values: [String: TypedValue]) async throws {
        let changed = try await storage.rowStore.update(table: "drawers", values: values,
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        #expect(changed == 1)
    }
}
