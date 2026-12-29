import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("Enqueue missing drawers")
struct EnqueueMissingDrawersTests {
    private static let now = Date(timeIntervalSince1970: 1_699_000_000)
    private static let baseline = Date(timeIntervalSince1970: 1_700_000_000)

    private func provision(kind: EstateKind = .glk) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "enqueue-missing-tests"),
            params: EstateProvisionParams(estateName: "Enqueue Missing Estate", kind: kind,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Self.now)
        return (kit, handle)
    }

    private func frames(_ room: String, _ count: Int) -> [CaptureFrame] {
        (0..<count).map { i in
            CaptureFrame(content: "\(room) record \(i) about quince marmalade and copper kettles", channel: .typed,
                room: room, latticeAnchor: .udc("000"), addedBy: "enqueue-missing", embeddingModelID: "deterministic")
        }
    }

    private func tree(_ estate: Estate) async throws -> [UUID: (name: String, depth: Int, root: String, updatedAt: Date)] {
        var out: [UUID: (name: String, depth: Int, root: String, updatedAt: Date)] = [:]
        var pending = [try #require(try await estate.nodeStore.rootNode())]
        while let node = pending.popLast() {
            out[node.id] = (node.lookupName, node.depth, node.merkleRoot.map { "\($0)" } ?? "nil", node.updatedAt)
            pending += try await estate.nodeStore.childNodes(parentId: node.id)
        }
        return out
    }

    @Test(arguments: [1, 3])
    func enqueuesMissingDrawersOnceAcrossPasses(_ count: Int) async throws {
        let (kit, handle) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.setReindexMaxJobsForTests(2)
        let selected = try await kit.captureBatch(handle, frames("selected", count), now: Self.now)
        let excluded = try await kit.captureBatch(handle, frames("excluded", 1), now: Self.now)
        let ids = Set(selected.map(\.id))
        #expect(try await kit.enqueueMissingDrawers(handle: handle, among: ids, now: Self.now) == MissingDrawersReport(enqueued: count, missing: count))
        #expect(try await kit.enqueueMissingDrawers(handle: handle, among: ids, now: Self.now) == MissingDrawersReport(enqueued: 0, missing: 0))
        #expect(try await kit.enqueueMissingDrawers(handle: handle, among: Set(excluded.map(\.id)), now: Self.now) == MissingDrawersReport(enqueued: 1, missing: 1))
    }

    @Test(arguments: [
        (1, MissingDrawersReport(enqueued: 1, missing: 1), MissingDrawersReport(enqueued: 1, missing: 2)),
        (2, MissingDrawersReport(enqueued: 2, missing: 2), MissingDrawersReport(enqueued: 0, missing: 2)),
    ])
    func reportCountsTheSweepsMissingSetWhenARivalSweepQueuesFirst(
        row: (Int, MissingDrawersReport, MissingDrawersReport)
    ) async throws {
        let (kit, handle) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave() }
        let drawers = try await kit.captureBatch(handle, frames("rival", 2), now: Self.now)
        let ids = Set(drawers.map(\.id))
        let rival = Set(drawers.prefix(row.0).map(\.id))
        await kit.setReindexPassStartHookForTests {
            let report = try await kit.enqueueMissingDrawers(handle: handle, among: rival, now: Self.now)
            #expect(report == row.1)
        }
        let report = try await kit.enqueueMissingDrawers(handle: handle, among: ids, now: Self.now)
        #expect(report == row.2)
    }

    @Test
    func closedHandleThrowsEstateNotOpen() async throws {
        let (kit, handle) = try await provision()
        try await kit.close(handle)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            _ = try await kit.enqueueMissingDrawers(handle: handle, among: nil, now: Self.now)
        }
    }

    @Test
    func locusOnlyEstateReturnsZero() async throws {
        let (kit, handle) = try await provision(kind: .locusOnly)
        defer { Task { try? await kit.close(handle) } }
        let drawers = try await kit.captureBatch(handle, frames("locus", 1), now: Self.now)
        #expect(try await kit.enqueueMissingDrawers(handle: handle, among: Set(drawers.map(\.id)), now: Self.now) == MissingDrawersReport(enqueued: 0, missing: 0))
    }

    @Test(arguments: [true, false])
    func rollupMatchesFullRecompute(scoped: Bool) async throws {
        let (kit, handle) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        _ = try await kit.captureBatch(handle, frames("untouched", 1), now: Self.now)
        _ = try await kit.reindexMissing(handle: handle, now: Self.now, retrainTail: false)
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))
        let estate = try await kit.estate(for: handle)
        try await estate.recomputeAllMerkleRoots(now: Self.baseline)
        let drawers = try await kit.captureBatch(handle, frames("room-a", 2), now: Self.baseline.addingTimeInterval(1))
        let among: Set<String>? = scoped ? Set(drawers.map(\.id)) : nil
        #expect(try await kit.enqueueMissingDrawers(handle: handle, among: among, now: Self.baseline.addingTimeInterval(2)) == MissingDrawersReport(enqueued: 2, missing: 2))
        let after = try await tree(estate)
        if scoped {
            let untouched = try #require(after.values.first { $0.name == "untouched" && $0.depth == 2 })
            #expect(untouched.updatedAt == Self.baseline)
        }
        let room = try #require(after.values.first { $0.name == "room-a" && $0.depth == 2 })
        #expect(room.root != "nil")
        try await estate.recomputeAllMerkleRoots(now: Self.baseline.addingTimeInterval(3))
        let recomputed = try await tree(estate)
        #expect(after.mapValues { $0.root } == recomputed.mapValues { $0.root })
    }

    @Test
    func nothingMissingLeavesEveryNodeTimestampUnchanged() async throws {
        let (kit, handle) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        _ = try await kit.captureBatch(handle, frames("settled", 1), now: Self.now)
        _ = try await kit.reindexMissing(handle: handle, now: Self.now, retrainTail: false)
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))
        let estate = try await kit.estate(for: handle)
        try await estate.recomputeAllMerkleRoots(now: Self.baseline)
        #expect(try await kit.enqueueMissingDrawers(handle: handle, among: nil, now: Self.baseline.addingTimeInterval(1)) == MissingDrawersReport(enqueued: 0, missing: 0))
        let after = try await tree(estate)
        #expect(!after.isEmpty)
        #expect(after.values.allSatisfy { $0.updatedAt == Self.baseline })
    }
}
