// EstateHostTests+FirstTickGraphAnalytics.swift (AriaResidentIntegrationTests)
//
// The host's first governor tick scans every live wing's tunnel graph. The
// test installs a capture sink as the process-wide Intellectus sink and enables
// the gate, so a sample from any suite running beside it reaches the capture:
// it lives in the integration group.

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

    /// The host's first governor tick runs graph analytics for each live wing: the
    /// Keystones centrality scan and the ConstellationLens community pass, both over
    /// the wing's tunnel graph. A wing with no live drawer is not scanned.
    ///
    /// Fixture, in one caller-owned estate. `openHostEstate` files no charter drawers,
    /// so the estate's wings are the three below, and no other wing can emit a row.
    ///   - `alpha`: two disjoint triangles, 6 drawers and 6 tunnels.
    ///   - `beta`: one triangle, 3 drawers and 3 tunnels.
    ///   - `retired`: a 4-drawer path with 3 tunnels. Every drawer is expunged after
    ///     the tunnels exist. The tunnels stay, and the wing has no live drawer.
    ///
    /// Expected rows are derived with `derivedGraphShape`, not written out.
    /// `recallTunnels` adds one synthetic containment tunnel per wing: its
    /// wing-scoped filter keeps the containment edge whose child is the wing's room
    /// node. Each scan therefore counts two structural nodes as well as the drawers.
    ///
    /// Attribution. The estate-wide centrality producer also emits a
    /// `centrality.score` row on the first tick, whose node count is the live-drawer
    /// count. The four counts alpha, beta, retired and the live-drawer count must be
    /// pairwise distinct so that every row names its source. `retired` is derived
    /// although the host must not scan it: its count must not appear.
    ///
    /// Timing. The first tick is not observable. The test starts the host, polls
    /// until one community row per live wing and the estate-wide centrality producer
    /// row have arrived, then calls stop(). Both duties must be admitted before stop()
    /// refuses future duties and joins the ones in flight without cancelling them.
    /// The snapshot taken after it therefore holds every scan, including a scan of
    /// `retired` that would start after the first two community rows.
    ///
    /// Timestamps. The host passes the governor's tick instant to Keystones and
    /// ConstellationLens, and the producer stamps with that same instant. This test
    /// leaves the governor's clock at the wall clock and stops the host before the
    /// second tick (60 s after the first), so the first tick falls inside the window
    /// read just before start() and just after stop(), and each row's ts must fall
    /// inside that window. The sibling test (EstateHostTests+FirstTickGovernorNow.swift)
    /// pins the clock and checks the exact instant.
    ///
    /// Runtime: 13 drawers, 12 tunnels and the first tick. The 20 s poll bound is reached
    /// only when the required completion rows do not all arrive.
    @Test("host first tick runs graph analytics for every live wing and no tombstoned wing",
          .timeLimit(.minutes(1)))
    func hostFirstTickRunsGraphAnalyticsForEveryLiveWing() async throws {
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

            // The setup must hold before the host runs: every retired drawer is
            // tombstoned, the retired wing still has its three tunnels, and the
            // estate's drawers sit in the three fixture wings only.
            let drawers = try await kit.allDrawers(in: handle)
            let tombstoned = drawers.filter {
                retiredIDs.contains($0.id) && $0.tombstonedAt != nil
            }
            try #require(tombstoned.count == retiredIDs.count,
                         "expected \(retiredIDs.count) tombstoned retired drawers, saw \(tombstoned.count)")
            // Stored tunnels only. recallTunnels also returns the wing's synthetic
            // containment tunnel, so it cannot count the fixture's three tunnels.
            let storedRetired = try await kit.allTunnels(in: handle).filter {
                $0.sourceWing == "retired" && $0.tombstonedAt == nil
            }
            try #require(storedRetired.count == 3,
                         "expected 3 live stored retired tunnels to survive the expunge, saw \(storedRetired.count)")
            let names = try await kit.resolveNodeNames(
                handle, parentNodeIds: drawers.map(\.parentNodeId))
            let wingNames = Set(names.values.map { $0.wing })
            try #require(wingNames == ["alpha", "beta", "retired"],
                         "the estate must hold only the fixture wings, saw \(wingNames.sorted())")

            // Derived before the host starts and before the capture is installed.
            let alpha = try await derivedGraphShape(kit, handle, wing: "alpha")
            let beta = try await derivedGraphShape(kit, handle, wing: "beta")
            let retired = try await derivedGraphShape(kit, handle, wing: "retired")
            let liveDrawerCount = drawers.filter { $0.tombstonedAt == nil }.count
            try #require(
                Set([alpha.nodes, beta.nodes, retired.nodes, liveDrawerCount]).count == 4,
                "node counts must be pairwise distinct so each row names its source: alpha \(alpha.nodes), beta \(beta.nodes), retired \(retired.nodes), live drawers \(liveDrawerCount)")
            let expectedCommunityRows = [
                "\(alpha.nodes)/\(alpha.communities)",
                "\(beta.nodes)/\(beta.communities)",
            ].sorted()
            let expectedCentralityNodes = [alpha.nodes, beta.nodes, liveDrawerCount]
                .map { String($0) }.sorted()

            let capture = MetricCapture()
            Intellectus.install(sink: capture)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            // makeHostConfig() sets brainTickMs to 60 s, so the run loop ticks once and then
            // sleeps until stop() wakes it.
            let before = Date().timeIntervalSince1970
            let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.caller))
            try await host.start()

            try await waitUntil(timeout: .seconds(20)) {
                let rows = capture.metrics.filter { $0.tags["estate"] == estateTag }
                return rows.filter {
                    $0.name == "community.assignment"
                }.count >= expectedCommunityRows.count && rows.contains {
                    $0.name == "centrality.score"
                        && $0.tags["node_count"] == String(liveDrawerCount)
                }
            }
            let report = await host.stop()
            let after = Date().timeIntervalSince1970

            let rows = capture.metrics.filter { $0.tags["estate"] == estateTag }
            let communities = rows.filter { $0.name == "community.assignment" }
            let centralities = rows.filter { $0.name == "centrality.score" }

            let communityRows = communities.map {
                "\($0.tags["node_count"] ?? "-")/\($0.tags["community_count"] ?? "-")"
            }.sorted()
            #expect(communityRows == expectedCommunityRows,
                    "community.assignment (node_count/community_count) for this estate: expected one row per live wing \(expectedCommunityRows), saw \(communityRows)")

            let centralityRows = centralities.map { $0.tags["node_count"] ?? "-" }.sorted()
            #expect(centralityRows == expectedCentralityNodes,
                    "centrality.score node_count for this estate: expected \(expectedCentralityNodes) (alpha, beta, then the live-drawer producer row), saw \(centralityRows)")
            #expect(!centralityRows.contains(String(retired.nodes)),
                    "centrality.score must not scan retired (node_count \(retired.nodes)); saw \(centralityRows)")

            let outside = (communities + centralities).filter { $0.ts < before || $0.ts > after }
            #expect(outside.isEmpty,
                    "recipe rows must carry ts within [\(before), \(after)]; outside: \(outside.map(\.ts))")
            #expect(report.liveWorkersAtClose == 0)
        }
    }
}
