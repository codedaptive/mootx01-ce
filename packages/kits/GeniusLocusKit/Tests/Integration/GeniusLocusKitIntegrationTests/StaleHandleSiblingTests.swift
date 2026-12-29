// Stale handles are refused without leaving cached queues, clocks, transports or recall generations.
// The owed reads' defaults and the dreaming HLC seam are in StaleHandleSiblingTests+Defaults.swift.
import Foundation
import Testing
import GeniusLocusKitTestSupport
import SubstrateTypes
@testable import GeniusLocusKit

@Suite("Stale handle siblings")
struct StaleHandleSiblingTests {
    @Test("throw estateNotOpen and leave no registry entry", arguments: staleHandleRows)
    func staleHandleThrows(_ row: StaleHandleRow) async throws {
        let (opener, handle) = try await openBareEstate()
        let kit: GeniusLocusKit
        if row.staleness == .closed {
            try await opener.close(handle)
            kit = opener
        } else {
            kit = GeniusLocusKit()
        }
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            switch row.verb {
            case .reclaim: _ = try await kit.reclaimStaleDutyJobs(for: handle)
            case .drain: _ = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
            case .enqueueRetrain: _ = try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now)
            case .enqueueFacts: _ = try await kit.enqueueDuty(.factsBackfill, in: handle, now: now)
            case .pay: _ = try await kit.payDutyUntilSettled(.retrainBasis, in: handle, now: now)
            case .rebuildAll: _ = try await kit.rebuildAllContainerCentroidLanes(handle, now: now)
            case .rebuildCentroids: _ = try await kit.rebuildContainerCentroids(handle, now: now)
            case .removeSources: try await kit.removeContainerCentroidSources(handle, sourceIDs: ["source"], now: now)
            case .foldSources: try await kit.foldContainerCentroidSources(handle, sourceIDs: ["source"], now: now)
            case .containerSignal: _ = try await kit.queryContainerSignal(handle, query: "test")
            case .finishAccepted, .finishRejected:
                let work = WorkKey(sourceRevision: .init(estateID: handle.estateUUID.uuidString.lowercased(),
                    sourceID: "source", contentDigest: "digest", contextRevision: "context"),
                    taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "policy")
                let profile = QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"],
                    packageID: "package", providerRecipeID: "recipe", contractVersion: 1, qualityProfileID: "quality", rank: 1)
                let ticket = try ProviderUpgradeTicket(workKey: work, previousResultID: "result", targetProfile: profile, firstOwedAt: 0)
                try await kit.finishProviderUpgrade(ticket, for: handle,
                    state: row.verb == .finishAccepted ? .accepted : .rejected, now: 0)
            case .upgradeOwed: _ = try await kit.providerUpgradeOwedCount(handle, taskID: "fact-extraction")
            case .prepareUpgrade: _ = try await kit.prepareProviderUpgradeBatch(handle, taskID: "fact-extraction", now: 0)
            case .arcticSignal: _ = try await kit.queryArcticSignal(handle, query: "test")
            case .scopedLSA: _ = try await kit.queryScopedLSA(handle, query: "test", wingIDs: ["wing"])
            case .rebuildWing: _ = try await kit.rebuildWingLSA(handle, wingID: "wing", now: now)
            case .rebuildScopedWingLexicons: _ = try await kit.rebuildScopedWingLexicons(handle, now: now)
            case .encodeOwedFactVectors: _ = try await kit.encodeOwedFactVectors(handle, now: now)
            case .rebuildWingLexicon: _ = try await kit.rebuildWingLexicon(handle, wingID: "wing", now: now)
            case .reindexMissing: _ = try await kit.reindexMissing(handle: handle, now: now)
            }
        }
        #expect(await kit.registry[handle] == nil)
        #expect(await kit.dreamingQueues[handle] == nil)
        #expect(await kit.dreamingHLCs[handle] == nil)
        #expect(await kit.serveTransports[handle] == nil)
        #expect(await kit.recallGenerations[handle] == nil)
        if row.staleness == .neverOpened { try await opener.close(handle) }
    }

    @Test("duty calls reject the close window", arguments: CloseWindowVerb.allCases)
    func closeWindowRejectsDuty(_ verb: CloseWindowVerb) async throws {
        let (kit, handle) = try await openBareEstate()
        try await kit.withCloseWindow(handle) {
            #expect(await kit.registry[handle] == nil)
            #expect(await kit.storages[handle] != nil)
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                switch verb {
                case .reclaim: _ = try await kit.reclaimStaleDutyJobs(for: handle)
                case .drain: _ = try await kit.drainDuty(.retrainBasis, in: handle, now: now)
                case .enqueueRetrain: _ = try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now)
                case .enqueueFacts: _ = try await kit.enqueueDuty(.factsBackfill, in: handle, now: now)
                case .pay: _ = try await kit.payDutyUntilSettled(.retrainBasis, in: handle, now: now)
                }
            }
            #expect(await kit.dreamingQueues[handle] == nil)
            #expect(await kit.dreamingHLCs[handle] == nil)
        }
        try await kit.close(handle)
    }

    @Test("mounting a stale handle is a no-op", arguments: Staleness.allCases)
    func staleHandleMount(_ staleness: Staleness) async throws {
        let (opener, handle) = try await openBareEstate()
        let kit: GeniusLocusKit
        if staleness == .closed {
            try await opener.close(handle)
            kit = opener
        } else {
            kit = GeniusLocusKit()
        }
        await kit.mountDreamingQueue(for: handle)
        #expect(await kit.dreamingQueues[handle] == nil)
        #expect(await kit.dreamingHLCs[handle] == nil)
        #expect(await kit.serveTransports[handle] == nil)
        if staleness == .neverOpened { try await opener.close(handle) }
    }

    @Test("setting transport on a stale handle leaves the default", arguments: Staleness.allCases)
    func staleHandleServeTransport(_ staleness: Staleness) async throws {
        let (opener, handle) = try await openBareEstate()
        let kit: GeniusLocusKit
        if staleness == .closed {
            try await opener.close(handle)
            kit = opener
        } else {
            kit = GeniusLocusKit()
        }
        await kit.setServeTransport(handle, .resident)
        #expect(await kit.serveTransport(for: handle) == .stdio)
        #expect(await kit.serveTransports[handle] == nil)
        if staleness == .neverOpened { try await opener.close(handle) }
    }
}
