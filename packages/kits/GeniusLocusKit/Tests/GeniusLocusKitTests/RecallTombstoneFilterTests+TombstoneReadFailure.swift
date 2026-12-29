// RecallTombstoneFilterTests+TombstoneReadFailure.swift
// RecallTombstoneFilterTests: a failed CorpusKit tombstone read on every lane (suite declared in RecallTombstoneFilterTests.swift).

import Testing
import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import SynapseKit
@testable import GeniusLocusKit

extension RecallTombstoneFilterTests {
    // MARK: - Failed CorpusKit tombstone read (failure rule)

    /// When the CorpusKit tombstone read fails on the browse scan, recall does not
    /// throw, serves no tombstoned drawer, names `corpus.tombstones` among its
    /// degraded stages, and marks the fetch as a transient failure.
    @Test func scanLaneTombstoneReadFailureDegradesWithoutThrowing() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let removed = try await kit.capture(handle, frame("scan failure victim drawer"), now: now)
        _ = try await kit.capture(handle, frame("scan failure kept drawer"), now: now.addingTimeInterval(1))
        try await tombstone(removed.id, storage: storage)
        let cell = await registerFaultingIndexState(kit, handle: handle, storage: storage)
        cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))

        let request = recallRequest(fallback: .allowDegraded)
        let result = try await kit.recall(handle, request, now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == removed.id },
                "the tombstoned drawer is not served when the tombstone read fails")
        #expect(result.degradedStages.contains("corpus.tombstones"),
                "the failed read is named in the degraded stages (got \(result.degradedStages))")
        let (_, fetched) = try await kit.planAndFetchUnionBest(
            handle, request, frontierK: 64, bm25ListCap: 64, now: now)
        #expect(fetched.transientFailure, "the failed tombstone read marks the fetch as a transient failure")
    }

    /// When the CorpusKit tombstone read fails for the graph lane, recall does not
    /// throw, the neighbours are dropped, so the tombstoned target is not served, and
    /// `corpus.tombstones` is named among the degraded stages with a transient failure.
    @Test func graphLaneTombstoneReadFailureDegradesWithoutThrowing() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let anchor = try await kit.capture(handle, frame("zyzzyva failure anchor drawer"), mode: .impatient, now: now)
        let target = try await kit.capture(handle, frame("graph failure target drawer"), mode: .impatient, now: now)
        let store = try await kit.ensureKGStore(for: handle, now: now)
        _ = try await store.addTunnel(Tunnel(
            id: "failure-link", sourceWing: "tombstone-filter", sourceRoom: "tombstone-filter",
            sourceDrawerId: anchor.id, targetWing: "tombstone-filter", targetRoom: "tombstone-filter",
            targetDrawerId: target.id, label: "failure-link", addedBy: "tombstone-filter-tests", filedAt: now))
        try await tombstone(target.id, storage: storage)
        let cell = await registerFaultingIndexState(kit, handle: handle, storage: storage)
        cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))

        let request = recallRequest(query: "zyzzyva", fallback: .allowDegraded)
        let result = try await kit.recall(handle, request, now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == target.id },
                "the tombstoned graph target is not served when the tombstone read fails")
        #expect(result.degradedStages.contains("corpus.tombstones"),
                "the failed read is named in the degraded stages (got \(result.degradedStages))")
        let (_, fetched) = try await kit.planAndFetchUnionBest(
            handle, request, frontierK: 64, bm25ListCap: 64, now: now)
        #expect(fetched.transientFailure, "the failed tombstone read marks the fetch as a transient failure")
    }

    /// When the CorpusKit tombstone read fails on a text query, the query reaches the
    /// BM25, Hamming and fingerprint lanes. No lane throws: no tombstoned drawer is
    /// served, `corpus.tombstones` is named once among the degraded stages, and the
    /// fetch is a transient failure.
    @Test func queryPathTombstoneReadFailureDegradesWithoutThrowing() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let victim = try await kit.capture(handle, frame("zyzzyva query victim drawer"), mode: .impatient, now: now)
        _ = try await kit.capture(handle, frame("zyzzyva query kept drawer"), mode: .impatient, now: now)
        try await tombstone(victim.id, storage: storage)
        let cell = await registerFaultingIndexState(kit, handle: handle, storage: storage)
        cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))

        let request = recallRequest(query: "zyzzyva", fallback: .allowDegraded)
        let result = try await kit.recall(handle, request, now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == victim.id },
                "the tombstoned drawer is not served when the tombstone read fails")
        #expect(result.degradedStages.filter { $0 == "corpus.tombstones" }.count == 1,
                "the failed read is named once in the degraded stages (got \(result.degradedStages))")
        #expect(!result.degradedStages.contains("vectorHamming.findNearest"),
                "a failed tombstone read is not named as a vector failure (got \(result.degradedStages))")
        let (_, fetched) = try await kit.planAndFetchUnionBest(
            handle, request, frontierK: 64, bm25ListCap: 64, now: now)
        #expect(fetched.transientFailure, "the failed tombstone read marks the fetch as a transient failure")
    }

    /// Query-path gate for the corpusOnly and hybrid lanes. When the tombstone read fails on
    /// a text query, the Hamming lane's failed read is the tombstone stage, not the vector
    /// stage: recall does not throw, no tombstoned drawer is served, and `corpus.tombstones`
    /// is named once among the degraded stages.
    @Test(arguments: [GLKRecallMode.corpusOnly, .hybrid])
    func queryPathTombstoneReadFailureNamesTombstoneStage(mode: GLKRecallMode) async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let victim = try await kit.capture(handle, frame("zyzzyva query victim drawer"), mode: .impatient, now: now)
        _ = try await kit.capture(handle, frame("zyzzyva query kept drawer"), mode: .impatient, now: now)
        try await tombstone(victim.id, storage: storage)
        let cell = await registerFaultingIndexState(kit, handle: handle, storage: storage)
        cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))

        let result = try await kit.recall(handle, request(mode, query: "zyzzyva", fallback: .allowDegraded), now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == victim.id },
                "\(mode): the tombstoned drawer is not served when the tombstone read fails (got \(result.degradedStages))")
        #expect(result.degradedStages.filter { $0 == "corpus.tombstones" }.count == 1,
                "\(mode): the failed read is named once in the degraded stages (got \(result.degradedStages))")
        #expect(!result.degradedStages.contains("vectorHamming.findNearest"),
                "\(mode): a failed tombstone read is not named as a vector failure (got \(result.degradedStages))")
    }

    /// Control for the query-path gates. A Hamming failure that is not the tombstone read
    /// is named `vectorHamming.findNearest` and does not name `corpus.tombstones`, on every
    /// lane that runs a Hamming read. The query-path gates' absence checks on
    /// `vectorHamming.findNearest` are only meaningful if each lane reaches its failure arm,
    /// and this test shows that arm names it.
    @Test(arguments: [GLKRecallMode.unionBest, .corpusOnly, .hybrid])
    func vectorHammingFailureWithoutTombstoneFaultIsNamedAsVectorStage(mode: GLKRecallMode) async throws {
        // This test emits vectorHammingDegraded; the shared hold keeps it out of an
        // exclusive sink-capturing test (DegradationCounterGateTests counts that sample).
        try await withIntellectusLock(exclusive: false) {
            let (kit, handle, _) = try await provisionGLKEstate()
            defer { Task { try? await kit.close(handle) } }
            _ = try await kit.capture(handle, frame("zyzzyva query kept drawer"), mode: .impatient, now: now)
            await kit._inject(vectorHammingError: GeniusLocusKitError.recallLaneUnavailable(.corpus))

            let result = try await kit.recall(handle, request(mode, query: "zyzzyva", fallback: .allowDegraded), now: now.addingTimeInterval(3_600))
            #expect(result.degradedStages.contains("vectorHamming.findNearest"),
                    "\(mode): a non-tombstone Hamming failure is named as the vector stage (got \(result.degradedStages))")
            #expect(!result.degradedStages.contains("corpus.tombstones"),
                    "\(mode): no tombstone read failed, so the tombstone stage is not named (got \(result.degradedStages))")
        }
    }

    /// Fingerprint-lane gate. The query has named entities, so the query fingerprint is
    /// non-nil and the fingerprint lane reads the tombstone set. The Hamming lane is
    /// forced to a generic failure, so the fingerprint lane's read is the only
    /// tombstone read on the query path. Its failed read names `corpus.tombstones` once.
    @Test func queryPathFingerprintTombstoneReadFailureNamesStage() async throws {
        try await withIntellectusLock(exclusive: false) {
            let (kit, handle, storage) = try await provisionGLKEstate()
            defer { Task { try? await kit.close(handle) } }
            let store = try #require(await kit.vectorStores[handle])
            var ids: [String] = []
            for body in ["Geneva Conference victim drawer", "Geneva Conference kept drawer"] {
                let drawer = try await kit.capture(handle, frame(body), mode: .impatient, now: now)
                // The Lane B row is built from the drawer's own text, as DistillationCycle builds it.
                let fingerprint = DistillationPipeline.queryFingerprint(
                    query: body, extractFeatures: DistillationPipeline.defaultExtractor)
                try await store.addVector(
                    itemID: drawer.id, engram: fingerprint, modelID: "distillation-features-v1",
                    modelVersion: "1", filedAt: now)
                ids.append(drawer.id)
            }
            let victim = try #require(ids.first)
            try await tombstone(victim, storage: storage)
            let cell = await registerFaultingIndexState(kit, handle: handle, storage: storage)
            cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))
            await kit._inject(vectorHammingError: GeniusLocusKitError.recallLaneUnavailable(.corpus))

            let request = recallRequest(query: "Recap the Geneva Conference outcomes", fallback: .allowDegraded)
            let result = try await kit.recall(handle, request, now: now.addingTimeInterval(3_600))
            #expect(!result.hits.contains { $0.id == victim },
                    "the tombstoned drawer is not served when the fingerprint lane's tombstone read fails")
            #expect(result.degradedStages.contains("vectorHamming.findNearest"),
                    "the forced Hamming failure is the generic stage (got \(result.degradedStages))")
            #expect(result.degradedStages.filter { $0 == "corpus.tombstones" }.count == 1,
                    "the fingerprint lane's failed read is named once (got \(result.degradedStages))")
        }
    }

    /// Fingerprint-lane gate for the corpusOnly and hybrid lanes. The Hamming lane is forced
    /// to a generic failure, so the fingerprint lane's read is the only tombstone read on the
    /// query path. Its failed read names `corpus.tombstones` once, and the forced Hamming
    /// failure stays named as the vector stage.
    @Test(arguments: [GLKRecallMode.corpusOnly, .hybrid])
    func fingerprintLaneTombstoneReadFailureNamesStage(mode: GLKRecallMode) async throws {
        try await withIntellectusLock(exclusive: false) {
            let (kit, handle, storage) = try await provisionGLKEstate()
            defer { Task { try? await kit.close(handle) } }
            let store = try #require(await kit.vectorStores[handle])
            var ids: [String] = []
            for body in ["Geneva Conference victim drawer", "Geneva Conference kept drawer"] {
                let drawer = try await kit.capture(handle, frame(body), mode: .impatient, now: now)
                // The Lane B row is built from the drawer's own text, as DistillationCycle builds it.
                let fingerprint = DistillationPipeline.queryFingerprint(
                    query: body, extractFeatures: DistillationPipeline.defaultExtractor)
                try await store.addVector(
                    itemID: drawer.id, engram: fingerprint, modelID: "distillation-features-v1",
                    modelVersion: "1", filedAt: now)
                ids.append(drawer.id)
            }
            let victim = try #require(ids.first)
            try await tombstone(victim, storage: storage)
            let cell = await registerFaultingIndexState(kit, handle: handle, storage: storage)
            cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))
            await kit._inject(vectorHammingError: GeniusLocusKitError.recallLaneUnavailable(.corpus))

            let result = try await kit.recall(
                handle, request(mode, query: "Recap the Geneva Conference outcomes", fallback: .allowDegraded), now: now.addingTimeInterval(3_600))
            #expect(!result.hits.contains { $0.id == victim },
                    "\(mode): the tombstoned drawer is not served when the fingerprint lane's tombstone read fails (got \(result.degradedStages))")
            #expect(result.degradedStages.contains("vectorHamming.findNearest"),
                    "\(mode): the forced Hamming failure is the generic stage (got \(result.degradedStages))")
            #expect(result.degradedStages.filter { $0 == "corpus.tombstones" }.count == 1,
                    "\(mode): the fingerprint lane's failed read is named once (got \(result.degradedStages))")
        }
    }

    /// When the CorpusKit tombstone read fails on the locusOnly bitmap drain, recall does
    /// not throw. The lane is empty, so neither the tombstoned drawer nor the live one is
    /// served, and `corpus.tombstones` is named once among the degraded stages. The
    /// locusOnly lane keeps no fetch cache, so there is no transient flag on this path.
    @Test(arguments: [GLKRecallMode.locusOnly, .nodeTreeNative])
    func locusOnlyTombstoneReadFailureDegradesWithoutThrowing(mode: GLKRecallMode) async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let victim = try await kit.capture(handle, frame("locus failure victim drawer"), now: now)
        _ = try await kit.capture(handle, frame("locus failure kept drawer"), now: now.addingTimeInterval(1))
        try await tombstone(victim.id, storage: storage)
        let cell = await registerFaultingIndexState(kit, handle: handle, storage: storage)
        cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))

        let result = try await kit.recall(handle, request(mode, fallback: .allowDegraded), now: now.addingTimeInterval(3_600))
        #expect(result.hits.isEmpty,
                "\(mode): a failed tombstone read empties the lane (got \(result.hits.map(\.id)))")
        #expect(result.degradedStages.filter { $0 == "corpus.tombstones" }.count == 1,
                "\(mode): the failed read is named once in the degraded stages (got \(result.degradedStages))")
    }

    /// Register a CorpusKit index state whose `corpus_index_state` reads fail on
    /// the armed cell. The tombstone writes already made stay on the plain storage;
    /// only GLK's tombstone reads go through the fault. Registering bumps the
    /// recall generation, so no cached fetch survives the swap.
    private func registerFaultingIndexState(
        _ kit: GeniusLocusKit, handle: EstateHandle, storage: any Storage
    ) async -> FaultCell {
        let cell = FaultCell(table: "corpus_index_state")
        let faulting = FaultingStorage(wrapping: storage, cell: cell)
        await kit.registerCorpusIndexState(CorpusIndexStateStore(storage: faulting), for: handle)
        return cell
    }
}
