// DeclaredStateLivenessRecallTests.swift
//
// Declared-state liveness sweeps for spotlight-parse-defects-2, groups G1 and G3.
// Each sweep seeds one drawer per state raw 0..<64 on one provisioned estate, reads
// through the public recall entry point, and compares the observed raw set with the
// contract set in one #expect, so a failure names the raws that disagree.
//
//   G1 hop-1 vague recall (`vagueRecall`): contract = cluster A {0,1,2,3}.
//   G3 similar recall (`similarRecall`, the paraphrase door): contract =
//      {0,1,2,3,17,18,19,32}. Superseded (16) never surfaces; decayed (17), withdrawn
//      (18) and expired (19), and declared rejected (32) do; tombstoned (33) and every undeclared
//      raw do not.
//
// Seeding. Each drawer is created by the production `capture` verb, so it carries
// the real content, corpus float row and column values. The write gate admits only
// the capture-initial state, so the raw under test is then written into the stored
// row's `adjectiveBitmap` with `rowStore.update`, the same single-column seed the
// LocusKit tombstone-filter fixtures use. G1 also sets the vague bit (operational
// bit 20) on the row and writes the distillation fingerprint through the
// test-support helper `fingerprintAllDrawers`, which calls the production
// `writeStructuralFingerprints`. The float lane was written by capture and is not
// touched by a state change, the same as production.
//
// The G3 filter is `any([state(.rejected), not(state(.rejected))])`: it admits every
// row, so the observed set is what `similarRecall` itself decides. It is written as a
// bitmap state filter on purpose. The default evaluator prepends `.currentlyBelieve`
// to any filter that is not a bitmap state filter, which would cut the sweep down to
// cluster A before `similarRecall` ran.

import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@testable import GeniusLocusKit
@testable import LocusKit

@Suite("G1 and G3 declared-state sweeps through the recall doors")
struct DeclaredStateSweepRecallTests {
    private let now = Date(timeIntervalSince1970: 1_800_000_000)
    /// Three sentences, so the structural fingerprint takes the intra-item reduction.
    private static let body = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist."
    /// The G1 probe: the vague tier is fingerprinted from the query text.
    private static let vagueQuery = "Project Falcon rollout checklist"
    /// G3 contract: explicitly admitted declared states for the paraphrase door.
    private static let similarLive: Set<Int> = [0, 1, 2, 3, 17, 18, 19, 32]
    /// Admits every row and still counts as a bitmap state filter (see the header).
    private static var everyRow: LocusKit.Filter {
        .any([.state(.rejected), .not(.state(.rejected))])
    }
    /// Recall limit for both doors. The provisioned estate's float lane returns 71
    /// pairs for the probe: the 64 seeded drawers plus 7 rows with no `drawers` row
    /// (ids 00000000-0000-0000-0000-000000000001 to ...007), which hydrate to nothing.
    /// A limit of 64 lets those 7 rows take pool slots, so the lowest-similarity
    /// drawers are cut before the state gate runs. 256 is above the lane size, so
    /// every seeded drawer reaches the gate.
    private static let poolLimit = 256

    private func provision(_ name: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "owner-\(name)"),
            params: EstateProvisionParams(
                estateName: name, kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        return (kit, handle)
    }

    /// One captured drawer per raw 0..<64. Each carries the body plus a marker
    /// sentence, so the rows are distinct and capture does not deduplicate them.
    /// Returns the drawer id for each raw.
    private func seed(_ kit: GeniusLocusKit, _ handle: EstateHandle, vague: Bool) async throws -> [Int: String] {
        // GeniusLocusKit is an actor: its storage registry is read across the isolation boundary.
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        var ids: [Int: String] = [:]
        for raw in 0..<64 {
            let frame = CaptureFrame(
                content: "\(Self.body) Marker \(raw) closes this row.",
                channel: .typed, room: "declared-state-sweep",
                latticeAnchor: .udc("000"), addedBy: "declared-state-sweep",
                embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, mode: .impatient, now: now)
            // The state column is the raw under test. The vague bit is OR-ed into the
            // captured operational bits, so every other bit stays as capture wrote it.
            let operational = drawer.operationalBitmap | (vague ? DrawerFeatureFlags.isVague.rawValue : 0)
            _ = try await storage.rowStore.update(
                table: "drawers",
                values: ["adjectiveBitmap": .bitmap(Int64(raw)), "operationalBitmap": .bitmap(operational)],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
            ids[raw] = drawer.id
        }
        return ids
    }

    // MARK: - G1: hop-1 vague recall

    /// Precondition: the live vague item is a hop-1 hit. A failure here is a
    /// fixture problem, not a liveness result.
    // slow: the positive control fingerprints the complete 64-state fixture used by the hop-1 liveness sweep.
    @Test("G1 precondition: the live vague item is a hop-1 hit")
    func liveVagueItemIsSurfaced() async throws {
        let (kit, handle) = try await provision("G1 precondition")
        let ids = try await seed(kit, handle, vague: true)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let result = try await kit.vagueRecall(handle, query: Self.vagueQuery, hitLimit: Self.poolLimit, now: now)
        #expect(result.vagueHits.contains { $0.id == ids[0] }, "raw 0 is a live vague item and must surface")
    }

    /// Hop 1 surfaces exactly the declared Cluster A vague items; all historical,
    /// terminal, and undeclared states are excluded.
    // slow: one fingerprinted drawer for every raw state is required to prove the exact hop-1 admission set, including undeclared states.
    @Test("G1: hop 1 surfaces exactly cluster A across 0..<64")
    func hopOneSurfacesExactlyClusterA() async throws {
        let (kit, handle) = try await provision("G1 sweep")
        let ids = try await seed(kit, handle, vague: true)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let result = try await kit.vagueRecall(handle, query: Self.vagueQuery, hitLimit: Self.poolLimit, now: now)
        let rawByID = Dictionary(uniqueKeysWithValues: ids.map { ($0.value, $0.key) })
        let observed = Set(result.vagueHits.compactMap { rawByID[$0.id] })
        #expect(observed == DeclaredStateSweepContract.clusterA,
                "\(DeclaredStateSweepContract.diff(observed, DeclaredStateSweepContract.clusterA))")
    }

    // MARK: - G3: similar recall

    /// Precondition: the live drawer is a paraphrase-door hit.
    // slow: the positive control uses the complete 64-state fixture so it validates the same paraphrase-door pool as the sweep.
    @Test("G3 precondition: the live drawer is a similar-recall hit")
    func liveDrawerIsSurfaced() async throws {
        let (kit, handle) = try await provision("G3 precondition")
        let ids = try await seed(kit, handle, vague: false)
        let hits = try await kit.similarRecall(handle, query: Self.body, limit: Self.poolLimit, filter: Self.everyRow)
        #expect(hits.contains { $0.id == ids[0] }, "raw 0 is a live drawer and must surface")
    }

    /// The state-naming frame isolates the similar-recall site gate, including
    /// declared history and rejected while excluding superseded, tombstoned, and undeclared raws.
    @Test("G3: similar recall surfaces exactly {0,1,2,3,17,18,19,32} across 0..<64")
    func similarRecallSurfacesDeclaredLiveSet() async throws {
        let (kit, handle) = try await provision("G3 sweep")
        let ids = try await seed(kit, handle, vague: false)
        let hits = try await kit.similarRecall(handle, query: Self.body, limit: Self.poolLimit, filter: Self.everyRow)
        let rawByID = Dictionary(uniqueKeysWithValues: ids.map { ($0.value, $0.key) })
        let observed = Set(hits.compactMap { rawByID[$0.id] })
        #expect(observed == Self.similarLive,
                "\(DeclaredStateSweepContract.diff(observed, Self.similarLive))")
    }
    @Test("K-81: an explicit rejected frame returns exactly raw 32")
    func g3SimilarRecallRejectedFrameReturnsOnlyDeclaredRaw32() async throws {
        let (kit, handle) = try await provision("K-81 rejected")
        let ids = try await seed(kit, handle, vague: false)
        let hits = try await kit.similarRecall(handle, query: Self.body, limit: Self.poolLimit, filter: .state(.rejected))
        #expect(Set(hits.map(\.id)) == Set([try #require(ids[32])]),
                "the explicit rejected frame must return declared raw 32, not undeclared sentinels")
    }

    // slow: the sensitivity-only frame must be checked against all 64 raw states to prove default liveness filtering.
    @Test("G3: a sensitivity-only frame defaults to exactly Cluster A across 64 raws")
    func g3SimilarRecallDefaultFrameSurfacesExactlyClusterA() async throws {
        let (kit, handle) = try await provision("G3 default twin")
        let ids = try await seed(kit, handle, vague: false)
        let hits = try await kit.similarRecall(handle, query: Self.body, limit: Self.poolLimit, filter: .sensitivityAtMost(.elevated))
        let rawByID = Dictionary(uniqueKeysWithValues: ids.map { ($0.value, $0.key) })
        let observed = Set(hits.compactMap { rawByID[$0.id] })
        #expect(observed == DeclaredStateSweepContract.clusterA,
                "default-frame twin: \(DeclaredStateSweepContract.diff(observed, DeclaredStateSweepContract.clusterA))")
    }

    // slow: all 64 raw states are recalled individually at each of four sensitivity tiers, including low-tier zero controls.
    @Test("G1: withheld counts cover exactly Cluster A at restricted and secret tiers")
    func g1Hop1WithheldCountIsExactlyClusterA() async throws {
        let (kit, handle) = try await provision("G1 withheld twin")
        let ids = try await seed(kit, handle, vague: true)
        let storage = try #require(await kit.storages[handle])
        // Populate the structural lane before high-tier restamping hides these rows.
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        // Isolate one candidate at a time without changing its lane fingerprint.
        for id in ids.values {
            _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(33)],
                where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        }
        for tier: Int64 in [0, 16, 32, 48] {
            var counted = Set<Int>()
            for raw in 0..<64 {
                let id = try #require(ids[raw])
                _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(Int64(raw) | (tier << 6))],
                    where: .eq(Column(table: "drawers", name: "id"), .text(id)))
                let result = try await kit.vagueRecall(handle, query: Self.vagueQuery, hitLimit: Self.poolLimit, now: now)
                let expected = tier >= 32 && DeclaredStateSweepContract.clusterA.contains(raw) ? 1 : 0
                #expect(result.withheldBySensitivity == expected,
                        "raw \(raw), tier \(tier): expected withheld count \(expected), got \(result.withheldBySensitivity)")
                if result.withheldBySensitivity > 0 { counted.insert(raw) }
                _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(33)],
                    where: .eq(Column(table: "drawers", name: "id"), .text(id)))
            }
            let expected: Set<Int> = tier >= 32 ? DeclaredStateSweepContract.clusterA : []
            #expect(counted == expected, "tier \(tier): nonzero high-tier controls and zero low-tier controls")
        }
    }

}
