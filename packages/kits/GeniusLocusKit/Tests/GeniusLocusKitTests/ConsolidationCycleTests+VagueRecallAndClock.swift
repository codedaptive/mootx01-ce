// ConsolidationCycleTests+VagueRecallAndClock.swift
// ConsolidationCycleTests: AC-3 bounded two-hop and the epoch-millisecond age and recall gates (suite declared in ConsolidationCycleTests.swift).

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
    // MARK: - AC-3: bounded two-hop

    @Test("AC-3: vagueRecall hydrates constituents, bounded by K and M")
    func vagueRecallBounded() async throws {
        let (kit, handle, clusterIDs, _, produced) = try await consolidatedEstate()
        #expect(produced == 1)

        let full = try await kit.vagueRecall(
            handle, query: "Project Falcon rollout checklist", now: testSupportEstateInstant)
        #expect(full.vagueHits.count == 1)
        let allVague = full.vagueHits.allSatisfy(\.isVague)
        #expect(allVague)
        #expect(Set(full.constituents.map(\.id)) == Set(clusterIDs),
                "hop 2 hydrates the full constituent set within bounds")

        // K bound: cluster of 4 with K=2 hydrates exactly 2.
        let kBound = try await kit.vagueRecall(
            handle, query: "Project Falcon rollout checklist",
            constituentsPerHit: 2, now: testSupportEstateInstant)
        #expect(kBound.constituents.count == 2)

        // M bound: M=1 wins over K.
        let mBound = try await kit.vagueRecall(
            handle, query: "Project Falcon rollout checklist",
            constituentsPerHit: 8, totalConstituents: 1, now: testSupportEstateInstant)
        #expect(mBound.constituents.count == 1)
    }

    // MARK: - R-309: epoch-millisecond clock for the age and recall gates

    /// Stamp all four captured Falcon members with one filing instant; omit unrelated bodies.
    /// Stamping stored rows makes the sweep exercise its real candidate reads.
    private func agedFixture(
        filedAt: Date
    ) async throws -> (GeniusLocusKit, EstateHandle, [String]) {
        let (kit, handle, _) = try await openEstate()
        var clusterIDs: [String] = []
        for body in clusterBodies {
            clusterIDs.append(try await captureItem(body: body, kit: kit, handle: handle))
        }
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: epochNow)
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        for id in clusterIDs {
            _ = try await storage.rowStore.update(
                table: "drawers",
                values: ["filedAt": .timestamp(filedAt)],
                where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        }
        return (kit, handle, clusterIDs)
    }

    // slow: three independently provisioned estates, each with four captures,
    // a fingerprint pass and a sweep, isolate the stored age boundaries.
    @Test("age gate compares filedAt to now - 90d in epoch milliseconds, inclusive at exactly 90d")
    func consolidationAgeGateUsesEpochMilliseconds() async throws {
        let ninetyDays = ConsolidationConfig().minimumAgeSeconds
        let cases: [(label: String, offset: TimeInterval, acts: Int, represented: Int)] = [
            ("justunder90d", -ninetyDays + 0.001, 0, 0),
            ("exact90d", -ninetyDays, 1, 4),
            ("justover90d", -ninetyDays - 0.001, 1, 4),
        ]
        for age in cases {
            let planned = epochNow.addingTimeInterval(age.offset)
            let (kit, handle, clusterIDs) = try await agedFixture(filedAt: planned)
            let estate = try await kit.estate(for: handle)
            let stored = try await estate.getDrawers(ids: clusterIDs)
            #expect(stored.count == 4, "\(age.label): all cluster members are stored")
            #expect(stored.allSatisfy { $0.filedAt == planned },
                    "\(age.label): every stored filedAt is the planted instant")

            #expect(try await kit.consolidationSweep(
                handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: epochNow) == age.acts,
                    "\(age.label): the entire cluster must pass the age gate to consolidate")
            let after = try await estate.getDrawers(ids: clusterIDs)
            #expect(after.count == 4, "\(age.label): all constituents remain stored")
            #expect(after.filter(\.representedByVague).count == age.represented,
                    "\(age.label): only age-eligible constituents are represented")
        }
    }

    // slow: five provisioned estates isolate recall windows; each captures and
    // fingerprints the four-member cluster before sweeping.
    @Test("recall-quiet window is [now - 30d, now] inclusive, in epoch milliseconds")
    func consolidationRecallQuietWindowUsesEpochMilliseconds() async throws {
        let windowStart = epochNow.addingTimeInterval(-ConsolidationConfig().recallQuietSeconds)
        let cases: [(label: String, recalledAt: Date, inWindow: Int, acts: Int, represented: Int)] = [
            ("hot1d", epochNow.addingTimeInterval(-86_400), 2, 0, 0),
            ("hotAtWindowStart", windowStart, 2, 0, 0),
            ("quietJustBeforeWindow", windowStart.addingTimeInterval(-0.001), 0, 1, 4),
            ("hotAtNow", epochNow, 2, 0, 0),
            ("quietAfterNow", epochNow.addingTimeInterval(0.001), 0, 1, 4),
        ]
        for window in cases {
            let (kit, handle, clusterIDs) = try await agedFixture(
                filedAt: epochNow.addingTimeInterval(-91 * 86_400))
            let estate = try await kit.estate(for: handle)
            // Two hot members leave two eligible, below the D5 minimum of three.
            try await estate.insertRecallTraces(clusterIDs.prefix(2).map {
                RecallTraceItem(target: $0, recalledAt: window.recalledAt, score: nil, operationalBitmap: 0)
            }, now: epochNow)
            let stored = try await estate.recentRecallTraces(
                since: epochNow.addingTimeInterval(-40 * 86_400),
                now: epochNow.addingTimeInterval(86_400))
            #expect(stored.count == 2, "\(window.label): both planted traces are stored")
            #expect(stored.allSatisfy { $0.recalledAt == window.recalledAt },
                    "\(window.label): every stored recalledAt is the planted instant")
            #expect(try await estate.recentRecallTraces(since: windowStart, now: epochNow).count == window.inWindow,
                    "\(window.label): the storage query uses the sweep's inclusive window")

            #expect(try await kit.consolidationSweep(
                handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: epochNow) == window.acts,
                    "\(window.label): only traces inside the quiet window block consolidation")
            let after = try await estate.getDrawers(ids: clusterIDs)
            #expect(after.count == 4, "\(window.label): all constituents remain stored")
            #expect(after.filter(\.representedByVague).count == window.represented,
                    "\(window.label): quiet constituents consolidate together")
        }
    }
}
