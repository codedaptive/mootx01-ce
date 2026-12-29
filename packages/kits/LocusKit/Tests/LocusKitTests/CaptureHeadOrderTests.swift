import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("CaptureHeadOrderTests", .scratchDirectory)
struct CaptureHeadOrderTests {
    private let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    private func storage(_ backend: String) -> any Storage {
        if backend == "InMemory" {
            return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        }
        return TestStorage.sqlite(TestScratch.directory.appendingPathComponent("head-order-\(UUID()).sqlite"))
    }

    private func frame(_ content: String, lineage: UUID? = nil, prior: String? = nil) -> CaptureFrame {
        var input = CaptureFrame(content: content, channel: .typed, room: "head-order-room",
                                 latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "capture-actor",
                                 embeddingModelID: "minilm-v6", lineageID: lineage)
        input.priorID = prior
        return input
    }

    private func setState(_ state: State, drawer: Drawer, storage: any Storage) async throws {
        let bitmap = (drawer.adjectiveBitmap & ~Int64(63)) | Int64(state.rawValue)
        _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    /// Accepted A permits B to be captured beside it without an implicit flip.
    private func siblings(_ backend: String, state: State, lineage: UUID = UUID()) async throws -> (any Storage, Estate, Drawer, Drawer) {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "head-order-owner"),
                                             now: t0)
        let a = try await estate.capture(frame("accepted named predecessor", lineage: lineage), now: Date(timeIntervalSince1970: 2_000_000_000))
        try await setState(.accepted, drawer: a, storage: base)
        let b = try await estate.capture(frame("lineage sibling", lineage: a.lineageID), now: a.filedAt.addingTimeInterval(1))
        try await setState(state, drawer: b, storage: base)
        return (base, estate, a, b)
    }

    /// Seed two live rows deliberately: a raw state update models an existing split head.
    private func checkImplicitOrder(_ backend: String, tied: Bool) async throws {
        let base = storage(backend)
        let store = try await DrawerStore(storage: base,
            hlc: HLCGenerator(nodeID: 7, lastPhysical: EpochMillis.from(t0)), now: t0)
        let lineage = UUID()
        // Oppose id order to time order unless time is tied: each key is independently observable.
        let lowID = "11111111-1111-1111-1111-111111111111"
        let highID = "22222222-2222-2222-2222-222222222222"
        let x = Drawer(id: tied ? lowID : highID, content: "older head",
                       parentNodeId: "head-order-room", addedBy: "capture-actor", filedAt: t0,
                       embeddingModelID: "minilm-v6", lineageID: lineage)
        let y = Drawer(id: tied ? highID : lowID, content: "newer head",
                       parentNodeId: "head-order-room", addedBy: "capture-actor",
                       filedAt: tied ? t0 : t0.addingTimeInterval(1),
                       embeddingModelID: "minilm-v6", lineageID: lineage)
        try await store.addDrawer(x, now: t0)
        try await setState(.accepted, drawer: x, storage: base)
        try await store.addDrawer(y, now: y.filedAt)
        try await setState(.active, drawer: x, storage: base)
        // The revive guard and implicit capture must agree on the same total-order head.
        #expect(try await store.livingSuccessorInLineage(lineageID: lineage, excludingID: "absent") == y.id)
        let z = Drawer(id: "33333333-3333-3333-3333-333333333333", content: "successor",
                       parentNodeId: "head-order-room", addedBy: "capture-actor", filedAt: t0.addingTimeInterval(2),
                       embeddingModelID: "minilm-v6", lineageID: lineage)
        try await store.addDrawer(z, now: z.filedAt)
        let drawers = try await store.allDrawers()
        #expect(drawers.first { $0.id == y.id }?.state == .superseded)
        #expect(drawers.first { $0.id == x.id }?.state == .active)
        let tunnels = try await store.allTunnels().filter { $0.kind == .supersedes && $0.sourceDrawerId == z.id }
        #expect(tunnels.map(\.targetDrawerId) == [y.id])
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func implicitSelectionPicksNewestFiledAt(_ backend: String) async throws {
        try await checkImplicitOrder(backend, tied: false)
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func implicitSelectionBreaksFiledAtTieByID(_ backend: String) async throws {
        try await checkImplicitOrder(backend, tied: true)
    }

    @Test(arguments: ["InMemory", "SQLite"], [State.active, .contested])
    func namedCaptureSupersedesLineageSiblings(_ backend: String, _ siblingState: State) async throws {
        // A fixed lineage with hex letters, so the uppercase check bites: a random UUID may carry no letters.
        let lineage = UUID(uuidString: "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D")!
        let (base, estate, a, b) = try await siblings(backend, state: siblingState, lineage: lineage)
        let c = try await estate.capture(frame("named successor", prior: a.id), now: b.filedAt.addingTimeInterval(1))
        #expect(try await estate._peekDrawer(id: a.id)?.state == .superseded)
        #expect(try await estate._peekDrawer(id: b.id)?.state == .superseded)
        let living = try await estate.allDrawers().filter {
            $0.lineageID == a.lineageID && ($0.state == .active || $0.state == .contested)
        }
        #expect(living.map(\.id) == [c.id])
        let tunnels = try await estate.activeTunnels(kinds: [.supersedes], touching: [c.id], direction: .outgoing)
        #expect(tunnels.count == 2)
        #expect(Set(tunnels.compactMap(\.targetDrawerId)) == Set([a.id, b.id]))
        #expect(tunnels.allSatisfy { $0.addedBy == c.addedBy && EpochMillis.from($0.filedAt) == EpochMillis.from(c.filedAt) })
        var flipClocks: [HLC] = []
        for old in [a, b] {
            let events = try await base.auditLog.eventsForRow(try #require(UUID(uuidString: old.id)))
                .filter { $0.verb == "supersede" }
            #expect(events.count == 1)
            let event = try #require(events.first)
            #expect(event.reason == "supersession cascade, lineageID 0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D")
            #expect(event.actor == c.addedBy)
            #expect(event.hlc.physicalTime == EpochMillis.from(c.filedAt))
            flipClocks.append(event.hlc)
        }
        #expect(flipClocks[0] < flipClocks[1], "the named prior must flip before its siblings")
    }

    @Test(arguments: ["InMemory", "SQLite"], [false, true])
    func namedCapturePendingSiblingRefuses(_ backend: String, _ batch: Bool) async throws {
        let (base, estate, a, olderPending) = try await siblings(backend, state: .accepted)
        let store = try await DrawerStore(storage: base,
            hlc: HLCGenerator(nodeID: 7, lastPhysical: EpochMillis.from(olderPending.filedAt)), now: t0)
        // Accepted rows avoid an implicit cascade; explicit time makes pending order independent of clock resolution.
        let pending = Drawer(id: "33333333-3333-3333-3333-333333333333", content: "newest pending sibling",
                             parentNodeId: olderPending.parentNodeId, addedBy: "capture-actor",
                             filedAt: olderPending.filedAt.addingTimeInterval(1),
                             embeddingModelID: "minilm-v6", lineageID: a.lineageID)
        try await store.addDrawer(pending, now: pending.filedAt)
        try await setState(.pending, drawer: olderPending, storage: base)
        try await setState(.pending, drawer: pending, storage: base)
        let storedOlder = try #require(try await estate._peekDrawer(id: olderPending.id))
        let storedNewest = try #require(try await estate._peekDrawer(id: pending.id))
        #expect(storedNewest.filedAt > storedOlder.filedAt)
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let auditIDs = try await base.auditLog.iterate(after: nil, rowID: nil, limit: 100).map(\.eventID)
        do {
            let input = frame("refused named successor", prior: a.id)
            if batch {
                _ = try await estate.captureBatch([frame("unrelated earlier batch write"), input], now: pending.filedAt.addingTimeInterval(1))
            } else {
                _ = try await estate.capture(input, now: pending.filedAt.addingTimeInterval(1))
            }
            Issue.record("\(backend): pending sibling must refuse")
        } catch let error as LocusKitError {
            #expect(error == .disciplineViolation(from: State.pending.rawValue, to: State.superseded.rawValue,
                reason: "cannot supersede a pending memory; confirm or reject it first (pending memory \(pending.id))"))
        }
        #expect(try await estate.allDrawers().sorted { $0.id < $1.id } == drawers)
        #expect(try await estate.allTunnels().sorted { $0.id < $1.id } == tunnels)
        #expect(try await base.auditLog.iterate(after: nil, rowID: nil, limit: 100).map(\.eventID) == auditIDs)
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func namedCaptureAcceptedSiblingStays(_ backend: String) async throws {
        let (_, estate, a, b) = try await siblings(backend, state: .accepted)
        let before = try await estate._peekDrawer(id: b.id)
        let c = try await estate.capture(frame("named successor", prior: a.id), now: b.filedAt.addingTimeInterval(1))
        #expect(try await estate._peekDrawer(id: a.id)?.state == .superseded)
        #expect(try await estate._peekDrawer(id: b.id) == before)
        let tunnels = try await estate.activeTunnels(kinds: [.supersedes], touching: [c.id], direction: .outgoing)
        #expect(tunnels.map(\.id) == ["supersedes:\(c.id):\(a.id)"])
    }

    private func checkSupersedesRecord(_ backend: String, batch: Bool) async throws {
        let (base, estate, a, b) = try await siblings(backend, state: .contested)
        try await setState(.active, drawer: a, storage: base)
        let input = frame("record successor", prior: a.id)
        let newDrawers: [Drawer]
        if batch {
            newDrawers = try await estate.captureBatch([frame("unrelated batch drawer"), input], now: b.filedAt.addingTimeInterval(1))
        } else {
            newDrawers = [try await estate.capture(input, now: b.filedAt.addingTimeInterval(1))]
        }
        let c = try #require(newDrawers.last)
        let tunnels = try await estate.activeTunnels(kinds: [.supersedes], touching: newDrawers.map(\.id), direction: .outgoing)
        #expect(tunnels.count == 2)
        #expect(Set(tunnels.map(\.id)) == Set(["supersedes:\(c.id):\(a.id)", "supersedes:\(c.id):\(b.id)"]))
        #expect(tunnels.allSatisfy { $0.sourceDrawerId == c.id })
        #expect(try await estate._peekDrawer(id: a.id)?.state == .superseded)
        #expect(try await estate._peekDrawer(id: b.id)?.state == .superseded)
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func namedCaptureWritesOneSupersedesTunnelPerFlip(_ backend: String) async throws {
        try await checkSupersedesRecord(backend, batch: false)
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func captureBatchWritesOneSupersedesTunnelPerFlip(_ backend: String) async throws {
        try await checkSupersedesRecord(backend, batch: true)

        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "head-order-owner"),
                                             now: t0)
        let a = try await estate.capture(frame("accepted batch prior"), now: t0)
        try await setState(.accepted, drawer: a, storage: base)
        // The named capture must also see an active sibling created earlier in this batch.
        let written = try await estate.captureBatch([
            frame("earlier batch sibling", lineage: a.lineageID),
            frame("unrelated batch drawer"),
            frame("named batch successor", prior: a.id)
        ], now: a.filedAt.addingTimeInterval(1))
        try #require(written.count == 3)
        let b = written[0]
        let c = written[2]
        let tunnels = try await estate.activeTunnels(kinds: [.supersedes], touching: written.map(\.id), direction: .outgoing)
        #expect(tunnels.count == 2)
        #expect(Set(tunnels.map(\.id)) == Set(["supersedes:\(c.id):\(a.id)", "supersedes:\(c.id):\(b.id)"]))
        #expect(tunnels.allSatisfy { $0.sourceDrawerId == c.id })
        #expect(Set(tunnels.compactMap(\.targetDrawerId)) == Set([a.id, b.id]))
        #expect(try await estate._peekDrawer(id: b.id)?.state == .superseded)
    }

    @Test(arguments: ["InMemory", "SQLite"])
    func namedCaptureLineageMismatchText(_ backend: String) async throws {
        let (base, estate, a, _) = try await siblings(backend, state: .active)
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let auditIDs = try await base.auditLog.iterate(after: nil, rowID: nil, limit: 100).map(\.eventID)
        do {
            _ = try await estate.capture(frame("mismatched successor", lineage: UUID(), prior: a.id), now: a.filedAt.addingTimeInterval(2))
            Issue.record("lineage mismatch must refuse")
        } catch let error as LocusKitError {
            #expect(error == .invalidContent("capture lineage must match the named predecessor's lineage"))
        }
        #expect(try await estate.allDrawers().sorted { $0.id < $1.id } == drawers)
        #expect(try await estate.allTunnels().sorted { $0.id < $1.id } == tunnels)
        #expect(try await base.auditLog.iterate(after: nil, rowID: nil, limit: 100).map(\.eventID) == auditIDs)
    }
}
