// EstateHostTests+FirstTickGovernorNow.swift (AriaResidentIntegrationTests)
//
// The host's first governor tick stamps its graph analytics with the governor's
// injected now. The test installs a capture sink as the process-wide Intellectus
// sink and enables the gate, so it lives in the integration group.

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import CognitionKit
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ObserverSink
import IntellectusLib
@testable import AriaResident

extension EstateHostTests {

    /// The host's first governor tick hands its `now` to the graph-analytics closure,
    /// which passes that instant to Keystones.run and ConstellationLens.run for every
    /// live wing. This test pins the governor's clock and checks each analytics row's
    /// ts against that exact instant. `hostFirstTickRunsGraphAnalyticsForEveryLiveWing`
    /// checks a window read from the wall clock; this test checks the instant itself.
    ///
    /// Entry point: `EstateHost.start()`, the host's real launch path. The pinned clock
    /// reaches the governor through `EstateHostConfig.governorClock`, which the host's
    /// launch hands to AutonomicGovernor. No governor is built by hand.
    ///
    /// Fixture: the same estate as that test, with alpha (6 drawers), beta (3
    /// drawers) and a tombstoned retired wing. Checked rows, for this estate only:
    ///   - one `community.assignment` row per live wing, alpha and beta;
    ///   - the two Keystones `centrality.score` rows for alpha and beta, matched by
    ///     node_count;
    ///   - every one of those rows has ts equal to the pinned instant, exactly.
    /// The producer `centrality.score` row (node_count = live-drawer count) is a
    /// control. It stamps with the governor's tick instant, so its ts shows that the
    /// clock seam reached the governor. It is not one of the analytics rows above.
    ///
    /// The governor ticks at start. The brain tick stays at 60 s, as in `makeHostConfig(_:)`,
    /// so the test stops the host before a second tick. Even on a later tick the
    /// fixed clock leaves the graph-analytics cadence not due, because no time
    /// elapses since its last run, so the analytics rows all come from the first
    /// tick.
    ///
    /// Runtime: the same 13 drawers, 12 tunnels and first tick as that test. The
    /// 20 s poll bound is reached only when the completion rows do not all arrive.
    @Test("host first tick stamps every wing's graph analytics with the governor's injected now",
          .timeLimit(.minutes(1)))
    func hostFirstTickStampsEveryWingsGraphAnalyticsWithTheGovernorsNow() async throws {
        try await intellectusGlobalGate.withLock {
            let kit = GeniusLocusKit()
            let handle = try await openHostEstate(in: kit)
            let estateTag = handle.estateUUID.uuidString

            _ = try await fileWing(kit, handle, wing: "alpha", drawerCount: 6,
                                   edges: [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3)])
            _ = try await fileWing(kit, handle, wing: "beta", drawerCount: 3,
                                   edges: [(0, 1), (1, 2), (2, 0)])
            let retiredIDs = try await fileWing(kit, handle, wing: "retired", drawerCount: 4,
                                                edges: [(0, 1), (1, 2), (2, 3)])
            for id in retiredIDs {
                _ = try await kit.expunge(handle, ExpungeFrame(
                    rowID: id, reason: "estate-host-tests: retired wing", confirmation: true),
                    now: Date())
            }

            // The fixture must hold before the host runs: every retired drawer is
            // tombstoned, and the estate's drawers sit in the three fixture wings only.
            let drawers = try await kit.allDrawers(in: handle)
            let tombstoned = drawers.filter {
                retiredIDs.contains($0.id) && $0.tombstonedAt != nil
            }
            try #require(tombstoned.count == retiredIDs.count,
                         "expected \(retiredIDs.count) tombstoned retired drawers, saw \(tombstoned.count)")
            let names = try await kit.resolveNodeNames(
                handle, parentNodeIds: drawers.map(\.parentNodeId))
            let wingNames = Set(names.values.map { $0.wing })
            try #require(wingNames == ["alpha", "beta", "retired"],
                         "the estate must hold only the fixture wings, saw \(wingNames.sorted())")

            // Derived before the host starts and before the capture is installed.
            let alpha = try await derivedGraphShape(kit, handle, wing: "alpha")
            let beta = try await derivedGraphShape(kit, handle, wing: "beta")
            let liveDrawerCount = drawers.filter { $0.tombstonedAt == nil }.count
            // Distinct counts let each row name its source by node_count.
            try #require(
                Set([alpha.nodes, beta.nodes, liveDrawerCount]).count == 3,
                "node counts must be pairwise distinct so each row names its source: alpha \(alpha.nodes), beta \(beta.nodes), live drawers \(liveDrawerCount)")
            let expectedCommunityRows = [
                "\(alpha.nodes)/\(alpha.communities)",
                "\(beta.nodes)/\(beta.communities)",
            ].sorted()
            let alphaNode = String(alpha.nodes)
            let betaNode = String(beta.nodes)
            let producerNode = String(liveDrawerCount)

            let capture = MetricCapture()
            Intellectus.install(sink: capture)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            // An integer-second instant far from the wall clock: the exact-equality
            // check is exact for it, and a row stamped with a wall-clock read fails it.
            let pinned = Date(timeIntervalSince1970: 1_600_000_000)
            let host = EstateHost(kit: kit, handle: handle,
                                  config: makeHostConfig(.caller, governorClock: { pinned }))
            try await host.start()

            try await waitUntil(timeout: .seconds(20)) {
                let rows = capture.metrics.filter { $0.tags["estate"] == estateTag }
                return rows.filter {
                    $0.name == "community.assignment"
                }.count >= expectedCommunityRows.count && rows.contains {
                    $0.name == "centrality.score"
                        && $0.tags["node_count"] == producerNode
                }
            }
            let report = await host.stop()
            #expect(report.liveWorkersAtClose == 0)

            let rows = capture.metrics.filter { $0.tags["estate"] == estateTag }
            let communities = rows.filter { $0.name == "community.assignment" }
            let centralities = rows.filter { $0.name == "centrality.score" }

            let communityRows = communities.map {
                "\($0.tags["node_count"] ?? "-")/\($0.tags["community_count"] ?? "-")"
            }.sorted()
            #expect(communityRows == expectedCommunityRows,
                    "community.assignment (node_count/community_count) for this estate: expected one row per live wing \(expectedCommunityRows), saw \(communityRows)")

            let wingCentralities = centralities.filter {
                $0.tags["node_count"] == alphaNode || $0.tags["node_count"] == betaNode
            }
            #expect(wingCentralities.count == 2,
                    "expected one Keystones centrality row each for alpha (node_count \(alphaNode)) and beta (node_count \(betaNode)), saw \(wingCentralities.map { $0.tags["node_count"] ?? "-" })")

            // Each analytics row must carry the governor's tick instant, exactly.
            // Counting the rows first keeps this loop from passing on an empty set.
            for row in communities + wingCentralities {
                let nodeCount = row.tags["node_count"] ?? "-"
                #expect(row.ts == pinned.timeIntervalSince1970,
                        "\(row.name) row with node_count \(nodeCount) carries ts \(row.ts); expected the pinned governor instant \(pinned.timeIntervalSince1970)")
            }

            // Control: the producer row carries the governor's tick instant too. That
            // shows the clock seam reached the governor.
            let producerRows = centralities.filter { $0.tags["node_count"] == producerNode }
            #expect(producerRows.count == 1,
                    "expected one producer centrality row (node_count \(producerNode)), saw \(producerRows.count)")
            for row in producerRows {
                #expect(row.ts == pinned.timeIntervalSince1970,
                        "producer centrality row with node_count \(producerNode) carries ts \(row.ts); expected the pinned governor instant \(pinned.timeIntervalSince1970)")
            }
        }
    }
}
