import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

/// Audited tunnel insert and unretire (LOCUSKIT_SPEC I-8: a state mutation writes its audit
/// row in the same transaction as the mutation). Gate names are shared with the Rust twin,
/// `tunnel_audit_tests`. Every gate runs on InMemory and SQLite.
///
/// Fault injection refuses the TARGET tunnel's audit event on both append routes (single and
/// batch) and the `tunnels` row writes. Drawer setup is never refused.
@Suite("TunnelAuditTests", .scratchDirectory)
struct TunnelAuditTests {

    // MARK: - Fixtures

    /// A DrawerStore over a fresh backend, with one endpoint drawer at `endpointTier`.
    /// The storage is the refusing wrapper, so a test arms faults on `storage.faults`.
    func makeHarness(_ backend: String, hlc: HLCGenerator? = nil,
                     endpointTier: AdjectiveSensitivity = .normal) async throws -> Harness {
        let base = makeBase(backend)
        let storage = TunnelAuditStorage(inner: base)
        let store = try await DrawerStore(storage: storage, hlc: hlc, now: auditEpoch)
        let endpoint = try await seedEndpoint(base: base, store: store, tier: endpointTier)
        return Harness(store: store, storage: storage, base: base, endpoint: endpoint)
    }

    func makeBase(_ backend: String) -> any Storage {
        if backend == "InMemory" {
            return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        }
        return TestStorage.sqlite(TestStorage.tempURL())
    }

    /// One wing and room, and one drawer at `tier` in it.
    func seedEndpoint(base: any Storage, store: DrawerStore, tier: AdjectiveSensitivity) async throws -> Drawer {
        let nodes = NodeStore(storage: base)
        let root = try await nodes.createRoot(displayName: "Estate", now: auditEpoch)
        let wing = try await nodes.createNode(displayName: "Wing", parentId: root.id, now: auditEpoch)
        let room = try await nodes.createNode(displayName: "Room", parentId: wing.id, now: auditEpoch)
        let drawer = Drawer(
            id: TestStorage.tid("tunnel-endpoint"), content: "endpoint evidence",
            parentNodeId: room.id.uuidString, addedBy: "test", filedAt: auditEpoch,
            embeddingModelID: "test-model", adjectiveBitmap: Int64(tier.rawValue) << 6)
        try await store.addDrawer(drawer, now: auditEpoch)
        return drawer
    }

    struct Harness {
        let store: DrawerStore
        let storage: TunnelAuditStorage
        /// The unwrapped backend, read for snapshots and audit counts.
        let base: any Storage
        let endpoint: Drawer
    }

    /// A tunnel from a room-level or drawer-level source to a room-level target.
    func tunnel(_ id: String, label: String = "edge", kind: TunnelKind = .references,
                sourceDrawerID: String? = nil, operational: Int64 = 0, provenance: Int64 = 0,
                adjective: Int64 = 0, filedAt: Date = auditEpoch.addingTimeInterval(10),
                tombstonedAt: Date? = nil, ext: String? = nil) -> Tunnel {
        Tunnel(
            id: id, sourceWing: "src", sourceRoom: "room-a", sourceDrawerId: sourceDrawerID,
            targetWing: "tgt", targetRoom: "room-b", label: label, kind: kind,
            adjectiveBitmap: adjective, operationalBitmap: operational, provenanceBitmap: provenance,
            addedBy: "tunnel-author", filedAt: filedAt, tombstonedAt: tombstonedAt, ext: ext)
    }

    func at(_ seconds: TimeInterval) -> Date {
        auditEpoch.addingTimeInterval(seconds)
    }

    /// Inserts a fresh tunnel at `now` and checks its genesis event: the HLC carries `logical`
    /// ticks, the estate and row are the store's own, and the event id is the content id of
    /// that HLC and the stored triple.
    func assertSubsequentInsert(_ h: Harness, _ label: String, logical: Int32, now: Date) async throws {
        let estate = await h.store.estateUuid
        let id = TestStorage.tid("clock-subsequent-\(label)")
        _ = try await h.store.addTunnelAudited(tunnel(id), changedBy: "clock-actor", now: now)
        let event = try #require(try await auditEvents(h.base, id).first)
        let hlc = HLC(physicalTime: EpochMillis.from(now), logicalCount: logical, nodeID: 7)
        #expect(event.hlc == hlc, "\(label): the attempt carries logical \(logical)")
        #expect(event.estateUuid == estate, "\(label): the event belongs to this estate")
        #expect(event.eventID == AuditGate.contentID(
            estateUuid: estate, rowId: event.rowId, hlc: hlc, verb: "capture",
            after: event.afterBitmaps, afterAnchor: event.afterLatticeAnchor),
            "\(label): the event id is the content id of the stamped HLC")
    }

    /// Every stored column of the tunnel row, read through the unwrapped backend.
    func rawRow(_ base: any Storage, _ id: String) async throws -> [String: TypedValue]? {
        let rows = try await base.rowStore.query(
            table: "tunnels", where: .eq(Column(table: "tunnels", name: "id"), .text(id)),
            orderBy: [], limit: nil, offset: nil)
        return rows.first?.values
    }

    func auditCount(_ base: any Storage) async throws -> Int {
        try await base.auditLog.count()
    }

    /// The audit events of the row a tunnel id maps to.
    func auditEvents(_ base: any Storage, _ id: String) async throws -> [AuditEvent] {
        try await base.auditLog.eventsForRow(RowKeyDerivation.deterministicRowKey(from: id))
    }

    /// The error an operation throws, or nil when it returns.
    func thrownError(_ operation: () async throws -> Void) async -> (any Error)? {
        do {
            try await operation()
            return nil
        } catch {
            return error
        }
    }

    func isInvalidContent(_ error: (any Error)?) -> Bool {
        guard let locusError = error as? LocusKitError else { return false }
        if case .invalidContent = locusError { return true }
        return false
    }
}

// MARK: - File-scope fixtures

/// The filing time the fixtures share. Every tunnel time is an offset from it.
private let auditEpoch = Date(timeIntervalSince1970: 1_700_000_000)
