import Foundation
import Testing
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

private final class ProjectionEvents: @unchecked Sendable {
    private let lock = NSLock()
    private var events: [String] = []
    private var projections: [DrawerMapping.ExportProjection] = []

    func projected(_ projection: DrawerMapping.ExportProjection) {
        lock.withLock {
            events.append("projection")
            projections.append(projection)
        }
    }

    func wrote() { lock.withLock { events.append("fromIR") } }

    func snapshot() -> ([String], [DrawerMapping.ExportProjection]) {
        lock.withLock { (events, projections) }
    }
}

private struct ProjectionRecordingAdapter: VaultAdapter {
    let events: ProjectionEvents
    func toIR(vaultURL: URL) throws -> [NoteIR] { [] }
    func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws { events.wrote() }
}

@Suite("VaultBridgeProjectionHandoff")
struct VaultBridgeProjectionHandoffTests {
    @Test func projectionPrecedesAdapterAndNamesActualRow() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "projection-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let captured = try await kit.capture(handle, CaptureFrame(
            content: "Benzene ring", channel: .typed, room: "chemistry",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1"), now: now)
        let drawers = try await kit.recall(handle, RecallFrame(
            filterChain: [.currentlyBelieve, .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                          .any([.trustworthy, .requiresConfirmation])], hydrationLevel: .full), now: now)
        let drawer = try #require(drawers.first { $0.lineageID == captured.lineageID })
        let events = ProjectionEvents()
        let bridge = VaultBridge(kit: kit, adapter: ProjectionRecordingAdapter(events: events))
        try await bridge.export(estate: handle, to: URL(fileURLWithPath: "/memory-vault"),
                                scope: .believed, now: now, progress: nil, withholdingPaths: [],
                                onProjection: { events.projected($0); return [] })
        let (order, projections) = events.snapshot()
        #expect(order == ["projection", "fromIR"])
        #expect(projections.count == 1)
        let projection = try #require(projections.first)
        #expect(projection.notes.count == 1)
        #expect(projection.drawerIDByLineage[drawer.lineageID] == drawer.id)
    }
}
