// DreamingQueueTests+Frozen.swift
// Frozen-handle cases: frozen queue mounts, reads and recalls create no queue file and write nothing.
// Design notes and the enqueue contract: DreamingQueueTests.swift.

import Testing
import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SynapseKit
@testable import GeniusLocusKit

private struct FrozenQueueEncoder: SpanEncoder {
    let spec = EncoderModelSpec(modelID: "frozen-test-w60", modelVersion: "1.0", dim: 2,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "frozen-test",
        windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 512)
    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in [1, 0] } }
}

private struct FrozenQueueFixture {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let directory: URL
    let estateURL: URL
    let queueURL: URL
}

private func frozenQueueFixture(_ directory: URL, registerProvider: Bool = true) async throws -> FrozenQueueFixture {
    let estateURL = directory.appendingPathComponent("estate.sqlite")
    let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: estateURL),
                                            encryptionConfig: .plaintext)
    let owner = OwnerCredentials(ownerIdentifier: "frozen-dreaming-tests")
    let newDatabase = try newEstateDatabase(at: estateURL)
    let seedStorage = try SQLiteStorage(configuration: configuration)
    let seedKit = GeniusLocusKit()
    let seedHandle = try await seedKit.provision(newDatabase: newDatabase, storage: seedStorage, owner: owner,
        params: EstateProvisionParams(estateName: "Frozen queue", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: dreamingCaptureNow)
    let corpus = try #require(await seedKit.corpusKits[seedHandle])
    for i in 0..<4 {
        let content = i < 2 ? "ledger reconciled clerk entry \(i)" : "unrelated invoice archive \(i)"
        let drawer = try await seedKit.capture(seedHandle, CaptureFrame(content: content, channel: .typed,
            room: "frozen-recall", latticeAnchor: .udc("000"), addedBy: "frozen-tests",
            embeddingModelID: "test-model-v1"), now: dreamingCaptureNow.addingTimeInterval(TimeInterval(i)))
        #expect(try await corpus.indexContent(id: drawer.id, now: dreamingCaptureNow))
    }
    try await seedKit.close(seedHandle)
    guard case let .sqlite(queueURL, _) = try configuration.queueSibling(filename: "queue.sqlite").backend else {
        throw StorageError.featureGated(feature: "SQLite queue sibling required")
    }
    for suffix in ["", "-wal", "-shm"] {
        let url = URL(fileURLWithPath: queueURL.path + suffix)
        if FileManager.default.fileExists(atPath: url.path) { try FileManager.default.removeItem(at: url) }
    }

    let storage = try SQLiteStorage(configuration: configuration)
    let kit = GeniusLocusKit()
    // open has no lifetime parameter; the explicit in-memory store satisfies R-317.
    let handle = try await kit.open(storage: storage, owner: owner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: true, now: dreamingCaptureNow)
    try await kit.wireGLKSubstores(for: handle, backingStorage: storage,
                                   embeddingModels: [.deterministic], frozen: true, now: dreamingCaptureNow)
    if registerProvider {
        let vectors = try #require(await kit.vectorStores[handle])
        let encoder = FrozenQueueEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.registerSpanRerank(SpanEncoderQuerySeam(encoder: encoder),
            spanVectors: SynapseSpanVectorReader(store: vectors), head: 30, for: handle)
    }
    try #require(!FileManager.default.fileExists(atPath: queueURL.path),
                 "the queue sibling must be absent before the frozen operation")
    return FrozenQueueFixture(kit: kit, handle: handle, directory: directory,
                              estateURL: estateURL, queueURL: queueURL)
}

private struct FrozenQueueSnapshot {
    let names: Set<String>
    let main: Data
    let wal: Data?
    let traces: Int
}

private func frozenQueueSnapshot(_ fixture: FrozenQueueFixture) async throws -> FrozenQueueSnapshot {
    let wal = URL(fileURLWithPath: fixture.estateURL.path + "-wal")
    return try await FrozenQueueSnapshot(
        names: Set(FileManager.default.contentsOfDirectory(atPath: fixture.directory.path)),
        main: Data(contentsOf: fixture.estateURL),
        wal: FileManager.default.fileExists(atPath: wal.path) ? Data(contentsOf: wal) : nil,
        traces: fixture.kit.countRecallTraces(fixture.handle))
}

private func expectFrozenUnchanged(_ fixture: FrozenQueueFixture, _ before: FrozenQueueSnapshot) async throws {
    let after = try await frozenQueueSnapshot(fixture)
    #expect(after.names == before.names, "frozen operation must not create files")
    #expect(!FileManager.default.fileExists(atPath: fixture.queueURL.path), "frozen operation must not open queue sibling")
    #expect(after.main == before.main, "estate main bytes must be unchanged")
    #expect(after.wal == before.wal, "estate WAL bytes must be unchanged")
    #expect(after.traces == before.traces, "frozen operation must not write recall traces")
}

extension DreamingQueueTests {

    // slow: provisions and indexes a SQLite estate before reopening it frozen.
    @Test
    func frozenDreamingQueueMountIsTransientForTheHandle() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }
        let fixture = try await frozenQueueFixture(dir)
        let before = try await frozenQueueSnapshot(fixture)

        await fixture.kit.mountDreamingQueue(for: fixture.handle)
        let mounted = try #require(await fixture.kit.dreamingQueues[fixture.handle])
        #expect(mounted.estateTag == "dreaming_inmemory")
        let (first, _) = try await fixture.kit.ensureDreamingQueue(for: fixture.handle)
        let (second, _) = try await fixture.kit.ensureDreamingQueue(for: fixture.handle)
        #expect(mounted === first)
        #expect(first === second)

        let checkpoints = try await fixture.kit.factCheckpoints(fixture.handle)
        #expect(!checkpoints.isPersistent)
        let id = JobID(rawValue: "frozen-test-checkpoint")
        let stream = StreamID(rawValue: "frozen-test")
        let payload = Data("transient checkpoint".utf8)
        #expect(try await checkpoints.compareAndSwap(id: id, stream: stream, expected: nil,
            payload: payload, stamp: HLC(physicalTime: 1, logicalCount: 0, nodeID: 0)))
        #expect(try await checkpoints.read(id: id, stream: stream) == payload)
        try await expectFrozenUnchanged(fixture, before)
        try await fixture.kit.close(fixture.handle)
    }

    // slow: provisions and indexes a SQLite estate before reopening it frozen.
    @Test
    func frozenContainerReadWithoutProviderAnswersNoPublishedProvider() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }
        let fixture = try await frozenQueueFixture(dir, registerProvider: false)
        let before = try await frozenQueueSnapshot(fixture)
        let result = try await fixture.kit.querySignal(fixture.handle, SignalReadRequest(
            query: "ledger reconciled clerk", signal: SignalSelector(kind: .centroid, model: "arctic", scope: .estate), mode: "only"))
        #expect(result.readReceipt.availability == "missing")
        #expect(result.readReceipt.reason == "no_published_provider")
        try await expectFrozenUnchanged(fixture, before)
        try await fixture.kit.close(fixture.handle)
    }

    // slow: provisions and indexes a SQLite estate before reopening it frozen.
    @Test
    func frozenContainerReadCreatesNoQueueFile() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }
        let fixture = try await frozenQueueFixture(dir)
        let before = try await frozenQueueSnapshot(fixture)
        let result = try await fixture.kit.querySignal(fixture.handle, SignalReadRequest(
            query: "ledger reconciled clerk", signal: SignalSelector(kind: .centroid, model: "arctic", scope: .estate), mode: "only"))
        #expect(result.items.isEmpty)
        #expect(result.readReceipt.availability == "missing")
        #expect(result.readReceipt.reason == "frozen_checkpoints_unavailable")
        #expect(result.readReceipt.appliedSignal == nil)
        #expect(result.readReceipt.resolvedModelID == nil)
        try await expectFrozenUnchanged(fixture, before)
        try await fixture.kit.close(fixture.handle)
    }

    // slow: provisions and indexes a SQLite estate before reopening it frozen.
    @Test
    func frozenExternalRecallCreatesNoQueueFile() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }
        let fixture = try await frozenQueueFixture(dir)
        let before = try await frozenQueueSnapshot(fixture)
        let result = try await fixture.kit.recall(fixture.handle, GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20, fallback: .failClosed,
            queryText: "ledger reconciled clerk", origin: .external, recallShape: RecallShape.preset("no_vector")), now: dreamingCaptureNow.addingTimeInterval(3_600))
        #expect(result.hits.count >= 2, "the shaped recall must exercise dreaming enqueue")
        #expect(await fixture.kit.dreamingQueues[fixture.handle] == nil, "frozen recall must not enqueue dreaming work")
        try await expectFrozenUnchanged(fixture, before)
        try await fixture.kit.close(fixture.handle)
    }

    // slow: provisions and indexes a SQLite estate before reopening it frozen.
    @Test
    func frozenSignalSchedulerCreatesNoQueueFile() async throws {
        let dir = tempEstateDir(prefix: "glk-dreaming")
        defer { cleanup(dir: dir) }
        let fixture = try await frozenQueueFixture(dir)
        let before = try await frozenQueueSnapshot(fixture)
        _ = try await fixture.kit.ensureScheduler(for: fixture.handle)
        try await expectFrozenUnchanged(fixture, before)
        try await fixture.kit.close(fixture.handle)
    }
}
