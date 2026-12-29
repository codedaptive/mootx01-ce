import AriaMCPTestSupport
import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import ServingLib
import Testing
@testable import AriaMCP

@Suite("AriaV2EstateMapClusterATests", .scratchDirectory)
struct AriaV2EstateMapClusterATests {
    private func captureWithSensitivity(
        _ kit: GeniusLocusKit, _ handle: EstateHandle,
        content: String, room: String, sensitivity: AdjectiveSensitivity
    ) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(
            content: content, channel: .typed, room: room,
            latticeAnchor: .udc("004"), addedBy: "estate-map-cluster-a-test",
            embeddingModelID: "test-model-v1", sensitivity: sensitivity),
            now: Date(timeIntervalSince1970: 1_788_912_000))
    }

    @Test("map counts only current drawers and agrees with status")
    func mapExcludesSupersededAndRejectedDrawers() async throws {
        // The capture helper files at this instant; the mutations run at it too.
        let now = Date(timeIntervalSince1970: 1_788_912_000)
        let dir = ScratchDirectory.active.appendingPathComponent("cluster-a-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let estateURL = dir.appendingPathComponent("estate.sqlite3")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: estateURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: estateURL, busyTimeout: 5.0)))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "estate-map-cluster-a-test"),
            params: EstateProvisionParams(
                estateName: "estate map cluster a", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let room = "cluster-a-count-room"
        for content in ["current memory one", "current memory two"] {
            _ = try await captureWithSensitivity(kit, handle, content: content, room: room, sensitivity: .normal)
        }
        let superseded = try await captureWithSensitivity(
            kit, handle, content: "superseded memory", room: room, sensitivity: .normal)
        let rejected = try await captureWithSensitivity(
            kit, handle, content: "rejected memory", room: room, sensitivity: .normal)
        try await kit.mutate(handle, MutateFrame(rowID: superseded.id, kind: .supersede), now: now)
        let supersededState = try await kit.drawerById(in: handle, rowID: superseded.id)?.state
        try #require(supersededState == .superseded)
        try await kit.mutate(handle, MutateFrame(rowID: rejected.id, kind: .contest), now: now)
        let contestedState = try await kit.drawerById(in: handle, rowID: rejected.id)?.state
        try #require(contestedState == .contested)
        try await kit.mutate(handle, MutateFrame(rowID: rejected.id, kind: .reject), now: now)
        let rejectedState = try await kit.drawerById(in: handle, rowID: rejected.id)?.state
        try #require(rejectedState == .rejected)

        let map = try await dispatcher.dispatch(name: "moot_estate_map", arguments: .object([:]))
        let status = try await dispatcher.dispatch(name: "moot_estate_status", arguments: .object([:]))
        #expect(map.objectValue?["isError"] != .bool(true))
        #expect(status.objectValue?["isError"] != .bool(true))
        let mapData = try #require(map.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let statusData = try #require(status.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let wings = try #require(mapData["wings"]?.arrayValue)
        var rooms: [[String: JSONValue]] = []
        for wing in wings {
            let wingRooms = try #require(wing.objectValue?["rooms"]?.arrayValue)
            for wingRoom in wingRooms {
                rooms.append(try #require(wingRoom.objectValue))
            }
        }
        let targetRoom = try #require(rooms.first { $0["name"] == .string(room) })
        let roomCount = try #require(targetRoom["memory_count"]?.integerValue)
        #expect(roomCount == 2)
        var total: Int64 = 0
        for entry in rooms {
            total += try #require(entry["memory_count"]?.integerValue)
        }
        let statusCount = try #require(statusData["memory_count"]?.integerValue)
        #expect(total == statusCount)
    }
}
