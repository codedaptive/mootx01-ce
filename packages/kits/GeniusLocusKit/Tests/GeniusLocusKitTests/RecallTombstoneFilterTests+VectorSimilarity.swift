// RecallTombstoneFilterTests+VectorSimilarity.swift
// RecallTombstoneFilterTests: the vector-similarity pass (suite declared in RecallTombstoneFilterTests.swift).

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
    // MARK: - Vector-similarity pass

    /// The vector-similarity pass probes and pairs only live content. A
    /// tombstoned drawer is neither a probe nor a neighbour, and the live pair
    /// is still emitted.
    @Test func vectorSimilarityPassSkipsTombstonedDrawer() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let store = try #require(await kit.registeredVectorStore(for: handle))
        var ids: [String] = []
        for body in ["alpha proximity", "beta proximity", "gamma proximity"] {
            let drawer = try await kit.capture(handle, frame(body), now: now.addingTimeInterval(TimeInterval(ids.count)))
            try await store.addVector(
                itemID: drawer.id, engram: .zero, modelID: "minilm-v6",
                modelVersion: "v1", filedAt: now)
            ids.append(drawer.id)
        }
        let spec = VectorSimilaritySignal.spec(
            vectorStore: store, modelID: "minilm-v6",
            corpusIndexState: CorpusIndexStateStore(storage: storage))
        let context = SignalContext(
            signalID: SignalID(rawValue: VectorSimilaritySignal.signalName),
            handle: handle, now: now, lastRunAt: nil)
        func pairs(_ emissions: [SignalEmission]) -> [(String, String)] {
            emissions.compactMap { emission -> (String, String)? in
                guard case .associate(let association) = emission else { return nil }
                return (association.a, association.b)
            }
        }

        let before = pairs(await spec.emit(context))
        #expect(before.contains { $0.0 == ids[0] || $0.1 == ids[0] },
                "precondition: the victim pairs with a neighbour while live")

        try await tombstone(ids[0], storage: storage)
        let after = pairs(await spec.emit(context))
        #expect(!after.contains { $0.0 == ids[0] || $0.1 == ids[0] },
                "no emitted pair touches the tombstoned drawer")
        #expect(after.contains { Set([$0.0, $0.1]) == Set([ids[1], ids[2]]) },
                "the live neighbour pair is still emitted")
    }

    /// Without index state, the direct spec retains tombstoned and live pairs.
    @Test func vectorSimilarityWithoutIndexStateEmitsTombstonedPair() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let (store, ids) = try await provisionVectorSimilarityEstate(kit, handle: handle)
        try await tombstone(ids[0], storage: storage)
        let spec = VectorSimilaritySignal.spec(
            vectorStore: store, modelID: "minilm-v6", corpusIndexState: nil)
        let context = SignalContext(
            signalID: SignalID(rawValue: VectorSimilaritySignal.signalName),
            handle: handle, now: now, lastRunAt: nil)
        let pairs = await spec.emit(context).compactMap { emission -> (String, String)? in
            guard case .associate(let association) = emission else { return nil }
            return (association.a, association.b)
        }
        #expect(pairs.contains { $0.0 == ids[0] || $0.1 == ids[0] },
                "nil index state leaves the tombstoned drawer eligible as either endpoint")
        #expect(pairs.contains { Set([$0.0, $0.1]) == Set([ids[1], ids[2]]) },
                "the live neighbour pair is still emitted")
    }

    /// Default registration forwards the registered Corpus index state to the
    /// actual subscribed signal, excluding tombstones from both endpoints.
    @Test func defaultSpecsVectorSimilarityDropsTombstonedPair() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let (store, ids) = try await provisionVectorSimilarityEstate(kit, handle: handle)
        let registered = try await kit.registerDefaultStandingSignals(
            in: handle, vectorStore: store, now: now)
        let signalID = try #require(registered[VectorSimilaritySignal.signalName])

        // Synchronous callbacks and a lock keep collection complete when fire
        // returns, without detached tasks or timing-dependent waits.
        final class Collector: @unchecked Sendable {
            private let lock = NSLock()
            private var values: [(String, String)] = []
            func append(_ emission: SignalEmission) {
                guard case .associate(let association) = emission else { return }
                lock.withLock { values.append((association.a, association.b)) }
            }
            func take() -> [(String, String)] {
                lock.withLock {
                    let result = values
                    values.removeAll()
                    return result
                }
            }
        }
        let collector = Collector()
        _ = try await kit.signalSubscribe(signalID, in: handle) { collector.append($0) }
        try await kit.signalRequestFire(signalID, in: handle, now: now)
        let before = collector.take()
        #expect(before.contains { $0.0 == ids[0] || $0.1 == ids[0] },
                "precondition: the registered signal emits the victim while live")

        try await tombstone(ids[0], storage: storage)
        try await kit.signalRequestFire(signalID, in: handle, now: now.addingTimeInterval(1))
        let after = collector.take()
        #expect(!after.contains { $0.0 == ids[0] || $0.1 == ids[0] },
                "no registered-signal pair touches the tombstoned drawer at either endpoint")
        #expect(after.contains { Set([$0.0, $0.1]) == Set([ids[1], ids[2]]) },
                "the registered signal still emits the live neighbour pair")
    }

    /// Three drawers with identical vectors, so every pair is a neighbour pair
    /// while the tombstone reads succeed. Returns the vector store and the ids.
    private func provisionVectorSimilarityEstate(
        _ kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> (store: VectorStore, ids: [String]) {
        let store = try #require(await kit.registeredVectorStore(for: handle))
        var ids: [String] = []
        for body in ["alpha proximity", "beta proximity", "gamma proximity"] {
            let drawer = try await kit.capture(handle, frame(body), now: now.addingTimeInterval(TimeInterval(ids.count)))
            // Filed after the capture's own vector rows, so the newest-first
            // probe sample (`recentItemIDs`) is one of these drawers.
            try await store.addVector(
                itemID: drawer.id, engram: .zero, modelID: "minilm-v6",
                modelVersion: "v1", filedAt: now.addingTimeInterval(86_400 * 365 * 100))
            ids.append(drawer.id)
        }
        let newest = try await store.recentItemIDs(limit: 1)
        #expect(newest.count == 1 && ids.contains(newest[0]),
                "precondition: the newest probe is a minilm-v6 drawer (got \(newest))")
        return (store, ids)
    }

    /// The `vector_similarity.scan.summary` diagnostics of one pass.
    private func scanSummaries(_ emissions: [SignalEmission]) -> [String] {
        emissions.compactMap { emission -> String? in
            guard case .diagnostic(let report) = emission,
                  report.title == "vector_similarity.scan.summary" else { return nil }
            return report.detail
        }
    }

    /// The Associate frames of one pass.
    private func associateCount(_ emissions: [SignalEmission]) -> Int {
        emissions.filter { if case .associate = $0 { return true } else { return false } }.count
    }

    /// When the probe-filter tombstone read fails, the shipped pass emits exactly
    /// one `vector_similarity.scan.summary` naming the probe-source failure and no
    /// Associate frame, and does not name `corpus.tombstones`.
    @Test func vectorSimilarityProbeTombstoneReadFailureEmitsOneFailureSummary() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let (store, _) = try await provisionVectorSimilarityEstate(kit, handle: handle)
        let cell = FaultCell(table: "corpus_index_state")
        let spec = VectorSimilaritySignal.spec(
            vectorStore: store, modelID: "minilm-v6",
            corpusIndexState: CorpusIndexStateStore(storage: FaultingStorage(wrapping: storage, cell: cell)))
        let context = SignalContext(
            signalID: SignalID(rawValue: VectorSimilaritySignal.signalName),
            handle: handle, now: now, lastRunAt: nil)
        #expect(associateCount(await spec.emit(context)) > 0,
                "precondition: the pass pairs the drawers while the read succeeds")
        cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))

        let emissions = await spec.emit(context)
        let summaries = scanSummaries(emissions)
        #expect(emissions.count == 1, "the sole emission is the scan summary (got \(emissions.count) emissions)")
        #expect(summaries.count == 1, "exactly one scan summary (got \(summaries))")
        #expect(summaries.first?.hasPrefix("probe-source scan failed:") == true,
                "the summary names the probe-source failure (got \(summaries))")
        #expect(associateCount(emissions) == 0, "a failed probe read emits no Associate frame")
        #expect(!summaries.contains { $0.contains("corpus.tombstones") },
                "the pass does not name the recall stage corpus.tombstones (got \(summaries))")
    }

    /// When the neighbour-filter tombstone read fails, the probe's neighbour lane
    /// is empty, silently: no Associate frame, no failure diagnostic, and the
    /// success summary reports 0 candidate pairs. Probe limit 1 makes exactly one
    /// probe read (passes) and one neighbour read (fails).
    @Test func vectorSimilarityNeighbourTombstoneReadFailureEmptiesLaneSilently() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let (store, _) = try await provisionVectorSimilarityEstate(kit, handle: handle)
        func makeSpec(passCount: Int) -> (SignalSpec, NthQueryCounter) {
            let counter = NthQueryCounter(
                table: "corpus_index_state", passCount: passCount,
                error: StorageError.backendUnavailable(reason: "INJECTED_FAULT"))
            return (VectorSimilaritySignal.spec(
                vectorStore: store, modelID: "minilm-v6", probeLimit: 1,
                corpusIndexState: CorpusIndexStateStore(
                    storage: NthQueryFaultingStorage(wrapping: storage, counter: counter))), counter)
        }
        let context = SignalContext(
            signalID: SignalID(rawValue: VectorSimilaritySignal.signalName),
            handle: handle, now: now, lastRunAt: nil)
        let (healthy, healthyCounter) = makeSpec(passCount: .max)
        #expect(associateCount(await healthy.emit(context)) > 0,
                "precondition: the single probe pairs with its neighbours while the reads succeed")
        #expect(healthyCounter.queries == 2,
                "precondition: one probe read and one neighbour read (got \(healthyCounter.queries))")
        let (spec, counter) = makeSpec(passCount: 1)

        let emissions = await spec.emit(context)
        let summaries = scanSummaries(emissions)
        #expect(emissions.count == 1, "the sole emission is the scan summary (got \(emissions.count) emissions)")
        #expect(counter.queries == 2,
                "one probe read passed and one neighbour read failed (got \(counter.queries))")
        #expect(associateCount(emissions) == 0, "a failed neighbour read emits no Associate frame")
        #expect(summaries.count == 1, "exactly one scan summary (got \(summaries))")
        #expect(!summaries.contains { $0.contains("failed") },
                "a failed neighbour read raises no failure diagnostic (got \(summaries))")
        #expect(summaries.first?.contains("found 0 candidate pair(s)") == true,
                "the success summary reports 0 candidate pairs (got \(summaries))")
    }
}
