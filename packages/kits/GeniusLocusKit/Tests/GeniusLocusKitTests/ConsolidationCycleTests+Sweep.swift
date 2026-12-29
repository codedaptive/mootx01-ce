// ConsolidationCycleTests+Sweep.swift
// ConsolidationCycleTests: the sweep, its idempotence, the minimum cluster size and the recall-quiet gate (suite declared in ConsolidationCycleTests.swift).

import Testing
import struct ContextDistillLib.ReferenceExpansionLimits
import MootProductIdentity
import EngramLib
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import GeniusLocusKit

extension ConsolidationCycleTests {
    // MARK: - The act

    @Test("sweep consolidates the similar cluster and only it; constituents keep state (AC-5)")
    func sweepConsolidatesCluster() async throws {
        let (kit, handle, clusterIDs, aged, produced) = try await consolidatedEstate()
        #expect(produced == 1, "exactly the one similar cluster consolidates")

        let estate = try await kit.estate(for: handle)
        let constituents = try await estate.getDrawers(ids: clusterIDs)
        #expect(constituents.count == clusterIDs.count)
        for drawer in constituents {
            #expect(drawer.representedByVague, "every constituent carries bit 21")
            #expect(!drawer.isVague, "constituents are not vague items")
            // AC-5: consolidation supersedes nothing — rows remain present and
            // fetchable with their content intact (state untouched is asserted
            // at the LocusKit layer in ConsolidationTransactionTests; here we
            // pin the GLK-visible half: no tombstone, no content change).
            #expect(!drawer.content.isEmpty)
        }
        let recalled = try await kit.recall(handle, RecallFrame(
            filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc), now: aged)
        let vagueResult = recalled.first(where: { $0.isVague })
        let vague = try #require(vagueResult)
        // Distinct source bodies retain their grammar and document boundaries;
        // structural selection must not produce the consolidation's text.
        #expect(Set(vague.content.components(separatedBy: "\n\n")) == Set(clusterBodies))
    }

    @Test("sweep is idempotent — represented constituents leave the pool")
    func sweepIdempotent() async throws {
        let (kit, handle, _, aged, produced) = try await consolidatedEstate()
        #expect(produced == 1)
        let second = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(3600))
        #expect(second == 0, "re-running the sweep must not re-consolidate")
    }

    @Test("D5: fewer than three similar items never consolidate")
    func minimumClusterSizeHolds() async throws {
        let (kit, handle, _) = try await openEstate()
        for body in clusterBodies.prefix(2) {
            _ = try await captureItem(body: body, kit: kit, handle: handle)
        }
        for body in distinctBodies {
            _ = try await captureItem(body: body, kit: kit, handle: handle)
        }
        let now = Date()
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let produced = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: now.addingTimeInterval(91 * 86_400))
        #expect(produced == 0)
    }

    @Test("D3: recently-recalled items are hot and never consolidate")
    func recallQuietGateHolds() async throws {
        let (kit, handle, _) = try await openEstate()
        var ids: [String] = []
        for body in clusterBodies {
            ids.append(try await captureItem(body: body, kit: kit, handle: handle))
        }
        let now = Date()
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        // Trace one cluster member as recalled INSIDE the quiet window: the
        // cluster drops below D5 and nothing consolidates.
        let estate = try await kit.estate(for: handle)
        // Two hot members drop the similar cluster from 4 to 2 — below D5.
        // (One hot member would leave 3, which correctly still consolidates.)
        try await estate.insertRecallTraces([
            RecallTraceItem(
                target: ids[0],
                recalledAt: aged.addingTimeInterval(-86_400),
                score: nil,
                operationalBitmap: 0),
            RecallTraceItem(
                target: ids[1],
                recalledAt: aged.addingTimeInterval(-43_200),
                score: nil,
                operationalBitmap: 0),
        ], now: now)
        let produced = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged)
        #expect(produced == 0, "two hot members shrink the cluster below D5")
    }
}
