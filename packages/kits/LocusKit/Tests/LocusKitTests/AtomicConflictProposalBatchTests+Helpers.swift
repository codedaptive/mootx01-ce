import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension AtomicConflictProposalBatchTests {
    static func makeStorage(_ backend: Backend) -> any Storage {
        switch backend {
        case .sqlite:
            return TestStorage.sqlite(TestStorage.tempURL())
        case .inMemory:
            return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        }
    }

    static func makeFixture(_ backend: Backend) async throws -> Fixture {
        let storage = makeStorage(backend)
        let store = try await DrawerStore(storage: storage, now: base)
        return try await seed(storage: storage, store: store)
    }

    /// An estate on a SQLite file, seeded through its own store.
    static func makeEstateFixture() async throws -> (estate: Estate, fixture: Fixture) {
        let dir = TestScratch.directory.appendingPathComponent("batch-estate-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let storage = TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3"))
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
                                             now: base)
        let store = await estate.store
        let fixture = try await seed(storage: storage, store: store)
        return (estate, fixture)
    }

    /// One root, wing and room, and the four drawers filed into the room.
    static func seed(storage: any Storage, store: DrawerStore) async throws -> Fixture {
        let nodes = NodeStore(storage: storage)
        let root = try await nodes.createRoot(displayName: "Estate", now: base)
        let wing = try await nodes.createNode(displayName: "Wing", parentId: root.id, now: base)
        let room = try await nodes.createNode(displayName: "Room", parentId: wing.id, now: base)
        var drawers: [Drawer] = []
        for label in ["a", "b", "c", "d"] {
            let drawer = Drawer(
                id: TestStorage.tid("batch-\(label)"), content: "\(label) evidence",
                parentNodeId: room.id.uuidString, addedBy: "test", filedAt: base,
                embeddingModelID: "test-model")
            try await store.addDrawer(drawer, now: base)
            drawers.append(drawer)
        }
        return Fixture(store: store, storage: storage,
                       a: drawers[0], b: drawers[1], c: drawers[2], d: drawers[3])
    }

    /// A fixture request for one pair, using fresh rows and the Swift digest helpers. Its
    /// replay identity names the evidence, and its display label is the renewal identity.
    static func request(
        _ source: Drawer, _ target: Drawer,
        evidenceID: String = "evidence-1",
        decline: @escaping @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool = { _, _, _ in false }
    ) throws -> AtomicConflictProposalRequest {
        try S241Fixture.request(
            source: source, target: target,
            renewal: "tier1:\(S241Fixture.pairKey(source.id, target.id)):\(evidenceID)",
            replay: "aria-v2:selection-\(evidenceID)", tier: 1, decline: decline)
    }

    /// Changes a drawer's content after a request retained its digest, so that
    /// request no longer matches the fresh row.
    static func editContent(_ storage: any Storage, of drawer: Drawer, to content: String) async throws {
        try await S241Fixture.setColumn(storage, drawer: drawer.id, "content", .text(content))
    }

    static func contradicts(_ store: DrawerStore) async throws -> [Tunnel] {
        try await store.allTunnels().filter { $0.kind == .contradicts }
    }

    static func answers(_ batch: AtomicConflictProposalBatchOutcome) -> [Answer] {
        switch batch {
        case .filed(let outcomes): outcomes.map(filedAnswer)
        case .stale(let index): [.stale(index)]
        }
    }

    static func filedAnswer(_ outcome: FiledConflictProposalOutcome) -> Answer {
        switch outcome {
        case .created: .created
        case .existing: .existing
        case .settled: .settled
        }
    }

    /// A one-element batch answers what the single filer answers; its stale is index 0.
    static func singleAnswer(_ outcome: AtomicConflictProposalOutcome) -> Answer {
        switch outcome {
        case .created: .created
        case .existing: .existing
        case .settled: .settled
        case .stale: .stale(0)
        }
    }

    /// Every tunnel a filed batch names, in request order. A settled answer names none.
    static func filedTunnels(_ batch: AtomicConflictProposalBatchOutcome) -> [Tunnel] {
        guard case .filed(let outcomes) = batch else { return [] }
        return outcomes.compactMap { (outcome: FiledConflictProposalOutcome) -> Tunnel? in
            switch outcome {
            case .created(let tunnel), .existing(let tunnel): return tunnel
            case .settled: return nil
            }
        }
    }

    /// A pre-filed proposal in its terminal superseded lifecycle, carrying the stored
    /// replay label, so the replay settles.
    static func supersededTunnel(for r: AtomicConflictProposalRequest, source: Drawer, target: Drawer) -> Tunnel {
        Tunnel(
            id: UUID().uuidString,
            sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: source.id,
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: target.id,
            label: S241Fixture.stored(r.label, replay: r.replayIdentity), kind: .contradicts,
            operationalBitmap: Int64(TunnelLifecycle.superseded.rawValue << 3),
            addedBy: "test", filedAt: filedNow)
    }

    /// Prepares one scenario on a fresh fixture and returns the request to file against it.
    static func prepare(_ scenario: Scenario, _ backend: Backend) async throws -> (Fixture, AtomicConflictProposalRequest) {
        let f = try await makeFixture(backend)
        let r = try request(f.a, f.b)
        switch scenario {
        case .created:
            break
        case .existing:
            _ = try await f.store.fileAtomicConflictProposal(r, now: filedNow)
        case .settled:
            try await f.store.addTunnel(supersededTunnel(for: r, source: f.a, target: f.b))
        case .stale:
            try await editContent(f.storage, of: f.a, to: "a changed after analysis")
        }
        return (f, r)
    }
}
