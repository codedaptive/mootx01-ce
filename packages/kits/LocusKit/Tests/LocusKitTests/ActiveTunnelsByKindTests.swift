import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// `DrawerStore.activeTunnels(kinds:touching:direction:)` and its `Estate`
/// wrapper: the batched active-tunnel read by kind subset and direction.
///
/// The fixture is shared with the Rust port, tunnel for tunnel:
/// three kinds (references, respondsTo, supersedes), edges in both
/// directions, a tombstoned, a retired and a withdrawn tunnel, a room-level
/// edge, and a touching list of 300 drawer ids, so the 128-id chunks cross
/// two boundaries and one tunnel's ends fall in different chunks. Every
/// expectation is the exact ordered id list: `filedAt` ascending, then id.
@Suite("ActiveTunnelsByKindTests", .scratchDirectory)
struct ActiveTunnelsByKindTests {

    /// `d-000` … `d-299`: chunks `d-000…d-127`, `d-128…d-255`, `d-256…d-299`.
    private static let touching: [String] = (0..<300).map { String(format: "d-%03d", $0) }

    private static let base: TimeInterval = 1_700_000_000

    private func makeEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("lk-tunnels-by-kind-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return try await Estate.create(
            storage: TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3")),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: Date(timeIntervalSince1970: Self.base)
        )
    }

    private func tunnel(
        _ id: String, _ kind: TunnelKind, from source: String?, to target: String?,
        at offset: TimeInterval, tombstoned: Bool = false
    ) -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: "w", sourceRoom: "r1", sourceDrawerId: source,
            targetWing: "w", targetRoom: "r2", targetDrawerId: target,
            label: "edge-\(id)", kind: kind,
            addedBy: "bilby", filedAt: Date(timeIntervalSince1970: Self.base + offset),
            tombstonedAt: tombstoned ? Date(timeIntervalSince1970: Self.base + 500) : nil
        )
    }

    /// The shared fixture. Active, touching the list: t04 (10), t02 (50),
    /// t06 (60), t05 (70), t11 (80), t01 (100), t03 (100, ties t01 → id).
    private func seed(_ estate: Estate) async throws {
        let store = await estate.store
        try await store.addTunnel(tunnel("t01", .references, from: "d-005", to: "d-200", at: 100))
        try await store.addTunnel(tunnel("t02", .respondsTo, from: "d-150", to: "d-010", at: 50))
        try await store.addTunnel(tunnel("t03", .supersedes, from: "d-290", to: "d-020", at: 100))
        try await store.addTunnel(tunnel("t04", .references, from: "d-260", to: "d-261", at: 10))
        try await store.addTunnel(tunnel("t05", .respondsTo, from: "d-130", to: "x-outside", at: 70))
        try await store.addTunnel(tunnel("t06", .references, from: "x-outside", to: "d-140", at: 60))
        try await store.addTunnel(tunnel("t07", .references, from: "d-001", to: "d-002", at: 5, tombstoned: true))
        try await store.addTunnel(tunnel("t08", .respondsTo, from: "d-003", to: "d-004", at: 6))
        try await store.retireTunnel(id: "t08", changedBy: "bilby", now: Date(timeIntervalSince1970: Self.base))
        try await store.addTunnel(tunnel("t09", .supersedes, from: "d-006", to: "d-007", at: 7).withLifecycle(.withdrawn))
        try await store.addTunnel(tunnel("t10", .references, from: "x-a", to: "x-b", at: 1))
        try await store.addTunnel(tunnel("t11", .respondsTo, from: "d-250", to: nil, at: 80))
    }

    private static let threeKinds: Set<TunnelKind> = [.references, .respondsTo, .supersedes]

    @Test("both directions over 300 ids: every active touching tunnel once, filedAt then id")
    func bothDirectionsAcrossChunks() async throws {
        let estate = try await makeEstate()
        try await seed(estate)
        let read = try await estate.activeTunnels(kinds: Self.threeKinds, touching: Self.touching, direction: .both)
        #expect(read.map(\.id) == ["t04", "t02", "t06", "t05", "t11", "t01", "t03"])
    }

    @Test("outgoing matches the source end only")
    func outgoingMatchesSource() async throws {
        let estate = try await makeEstate()
        try await seed(estate)
        let read = try await estate.activeTunnels(kinds: Self.threeKinds, touching: Self.touching, direction: .outgoing)
        #expect(read.map(\.id) == ["t04", "t02", "t05", "t11", "t01", "t03"])
    }

    @Test("incoming matches the target end only")
    func incomingMatchesTarget() async throws {
        let estate = try await makeEstate()
        try await seed(estate)
        let read = try await estate.activeTunnels(kinds: Self.threeKinds, touching: Self.touching, direction: .incoming)
        #expect(read.map(\.id) == ["t04", "t02", "t06", "t01", "t03"])
    }

    @Test("a kind subset excludes the other kinds; the withdrawn supersedes edge never appears")
    func kindSubset() async throws {
        let estate = try await makeEstate()
        try await seed(estate)
        let two = try await estate.activeTunnels(
            kinds: [.references, .respondsTo], touching: Self.touching, direction: .both)
        #expect(two.map(\.id) == ["t04", "t02", "t06", "t05", "t11", "t01"])
        let supersedes = try await estate.activeTunnels(
            kinds: [.supersedes], touching: Self.touching, direction: .both)
        #expect(supersedes.map(\.id) == ["t03"])
    }

    @Test("a short list reads only its own ends; empty kinds or ids read nothing")
    func shortAndEmptyLists() async throws {
        let estate = try await makeEstate()
        try await seed(estate)
        #expect(try await estate.activeTunnels(kinds: Self.threeKinds, touching: ["d-200"], direction: .both)
            .map(\.id) == ["t01"])
        #expect(try await estate.activeTunnels(kinds: Self.threeKinds, touching: ["d-200"], direction: .outgoing)
            .isEmpty)
        #expect(try await estate.activeTunnels(kinds: [], touching: Self.touching, direction: .both).isEmpty)
        #expect(try await estate.activeTunnels(kinds: Self.threeKinds, touching: [], direction: .both).isEmpty)
    }

    @Test("tombstoned, retired and withdrawn tunnels are excluded although their ends are touched")
    func inactiveTunnelsExcluded() async throws {
        let estate = try await makeEstate()
        try await seed(estate)
        let ends = ["d-001", "d-002", "d-003", "d-004", "d-006", "d-007"]
        #expect(try await estate.activeTunnels(kinds: Self.threeKinds, touching: ends, direction: .both).isEmpty)
        // Present in the full-history view, so the exclusion is the filter's.
        let all = try await estate.store.allTunnels().map(\.id)
        #expect(all.contains("t08") && all.contains("t09"))
    }

    // Mixed-spelling estate (spec B-11b): `m1` has both endpoints uppercase,
    // `m2` lowercase, and `m3` a lowercase source with an uppercase target.
    // Reads match case-insensitively and return the stored spelling.
    private static let mixedA = "6f1c2a3b-4d5e-4f60-8a71-92b3c4d5e6f7"
    private static let mixedB = "0a1b2c3d-4e5f-4a6b-8c7d-8e9fa0b1c2d3"
    private static let mixedC = "deadbeef-0000-4000-8000-00000000c0de"

    private func seedMixed(_ estate: Estate) async throws {
        let store = await estate.store
        try await store.addTunnel(tunnel("m1", .references, from: Self.mixedA.uppercased(), to: Self.mixedB.uppercased(), at: 1))
        try await store.addTunnel(tunnel("m2", .respondsTo, from: Self.mixedB, to: Self.mixedC, at: 2))
        try await store.addTunnel(tunnel("m3", .references, from: Self.mixedC, to: Self.mixedA.uppercased(), at: 3))
    }

    @Test("mixed spellings match case-insensitively and keep the stored spelling")
    func mixedSpellingsMatchCaseInsensitively() async throws {
        let estate = try await makeEstate()
        try await seedMixed(estate)
        let kinds: Set<TunnelKind> = [.references, .respondsTo]
        // A lowercase request reaches the uppercase-stored ends, and an
        // uppercase request the lowercase-stored ones, in every direction.
        for a in [Self.mixedA, Self.mixedA.uppercased()] {
            #expect(try await estate.activeTunnels(kinds: kinds, touching: [a], direction: .both).map(\.id) == ["m1", "m3"])
            #expect(try await estate.activeTunnels(kinds: kinds, touching: [a], direction: .outgoing).map(\.id) == ["m1"])
            #expect(try await estate.activeTunnels(kinds: kinds, touching: [a], direction: .incoming).map(\.id) == ["m3"])
        }
        for c in [Self.mixedC, Self.mixedC.uppercased()] {
            #expect(try await estate.activeTunnels(kinds: kinds, touching: [c], direction: .both).map(\.id) == ["m2", "m3"])
        }
        // The endpoints come back in the spelling the estate stored.
        let read = try await estate.activeTunnels(kinds: kinds, touching: [Self.mixedB], direction: .both)
        #expect(read.map(\.id) == ["m1", "m2"])
        #expect(read.map { $0.sourceDrawerId } == [Self.mixedA.uppercased(), Self.mixedB])
        #expect(read.map { $0.targetDrawerId } == [Self.mixedB.uppercased(), Self.mixedC])
        // A requested id listed in both spellings reads each tunnel once.
        #expect(try await estate.activeTunnels(
            kinds: kinds, touching: [Self.mixedA, Self.mixedA.uppercased()], direction: .both).map(\.id) == ["m1", "m3"])
    }
}
