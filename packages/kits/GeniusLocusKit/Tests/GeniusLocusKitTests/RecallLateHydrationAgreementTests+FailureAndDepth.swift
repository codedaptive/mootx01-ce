// RecallLateHydrationAgreementTests+FailureAndDepth.swift
// RecallLateHydrationAgreementTests: cases (d)-(h), failed loads, the Hybrid index, Hamming depth and the frame drop (suite declared in RecallLateHydrationAgreementTests.swift).

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallLateHydrationAgreementTests {
    // MARK: (d) – (g)

    private func spanLedger(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> [String] {
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        var ids: [String] = []
        for i in 0..<200 {
            let padding = (0..<(i % 9 + 1)).map { "filler\($0 + i)" }.joined(separator: " ")
            let content = i % 4 == 0
                ? "ledger note \(i) \(padding) reconciled by clerk \(i % 13)"
                : "invoice archive \(i) \(padding) filed by assistant \(i % 11)"
            let drawer = try await kit.capture(handle, frame(content, room: "span-stage-tests"), now: Self.t0.addingTimeInterval(TimeInterval(ids.count)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        return ids
    }

    /// 100 drawers; only the oldest holds the query word, so it sits outside
    /// the locus lane's ranked head (frontier 64) but inside the scan.
    private func needleEstate(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> [String] {
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        var ids: [String] = []
        for i in 0..<100 {
            let content = i == 0 ? "needle in the oldest drawer" : "hay bale number \(i)"
            let drawer = try await kit.capture(handle, frame(content, room: "needle-room"), now: Self.t0.addingTimeInterval(TimeInterval(ids.count)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        return ids
    }

    // slow: the failed-load path retains the real lane candidates from the unchanged 200-row cross-port span ledger.
    @Test("(d) a failed union-best pool load keeps the pool's rows without a drawer")
    func failedPoolLoadKeepsRows() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await failedPoolLoadKeepsRowsBody() }
    }

    private func failedPoolLoadKeepsRowsBody() async throws {
        let (kit, handle) = try await open()
        let ids = try await spanLedger(kit, handle)
        await kit._inject(poolGetDrawersError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
        let result = try await kit.recall(handle, request(
            mode: .unionBest, scoring: .matrixAware, level: .structured, limit: 5, query: "ledger reconciled clerk"), now: Self.t0.addingTimeInterval(3_600))
        #expect(result.degradedStages.contains("pool.getDrawers"))
        #expect(!result.hits.isEmpty, "the query survives on the lane signals")
        #expect(result.hits.allSatisfy { $0.drawer == nil }, "no row loaded, so none carries a drawer")
        #expect(labelled(result, ids).allSatisfy { $0.0 != "unlabelled" })
    }

    @Test("(e) Hybrid's index is the whole locus scan: the scan's hit keeps its drawer when the extra-id load fails")
    func hybridIndexIsTheWholeScan() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await hybridIndexIsTheWholeScanBody() }
    }

    private func hybridIndexIsTheWholeScanBody() async throws {
        let (kit, handle) = try await open()
        let ids = try await needleEstate(kit, handle)
        await kit._inject(hybridGetDrawersError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
        let result = try await kit.recall(handle, request(
            mode: .hybrid, scoring: .raw, level: .full, limit: 1, query: "needle"), now: Self.t0.addingTimeInterval(3_600))
        #expect(result.degradedStages.contains("hybrid.getDrawers"))
        let hits = labelled(result, ids)
        #expect(hits.map(\.0) == ["d0"])
        #expect(hits.map(\.1) == [true], "the scan's row carries its drawer although the extra-id load failed")
    }

    @Test("(f) a failed CorpusOnly load keeps the candidates without a drawer")
    func failedCorpusOnlyLoadKeepsCandidates() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await failedCorpusOnlyLoadKeepsCandidatesBody() }
    }

    private func failedCorpusOnlyLoadKeepsCandidatesBody() async throws {
        let (kit, handle) = try await open()
        let ids = try await needleEstate(kit, handle)
        await kit._inject(corpusOnlyGetDrawersError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
        let result = try await kit.recall(handle, request(
            mode: .corpusOnly, scoring: .raw, level: .full, limit: 1, query: "needle"), now: Self.t0.addingTimeInterval(3_600))
        #expect(result.degradedStages.contains("corpusOnly.getDrawers"))
        #expect(labelled(result, ids).map(\.0) == ["d0"])
        #expect(result.hits.first?.drawer == nil)
    }

    @Test("(g) the Hybrid and CorpusOnly Hamming lane reads frontierK deep")
    func multiLaneHammingReadsFrontierK() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await multiLaneHammingReadsFrontierKBody() }
    }

    private func multiLaneHammingReadsFrontierKBody() async throws {
        let (kit, handle) = try await open()
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: WordCountAngleProvider(modelID: "minilm-v6"))])
        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        var ids: [String] = []
        // Rows past the frontier (64) sort first by body; the lane must never
        // read them. The provider's engram is zero for every text, so the
        // Hamming lane ties every row.
        for i in 0..<80 {
            let content = i < 64 ? "zeta \(i)" : "alpha \(i)"
            let drawer = try await kit.capture(handle, frame(content, room: "depth-room"), now: Self.t0.addingTimeInterval(TimeInterval(ids.count)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            let engram = try await corpus.embed(content)
            try await vectorStore.addVector(itemID: drawer.id, engram: engram, modelID: modelID,
                                            modelVersion: "1", filedAt: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        for mode in [GLKRecallMode.corpusOnly, .hybrid] {
            let result = try await kit.recall(handle, request(
                mode: mode, scoring: .raw, level: .full, limit: 10, query: "queryword"), now: Self.t0.addingTimeInterval(3_600))
            #expect(labelled(result, ids).map(\.0) == ["d0", "d1"] + (10...17).map { "d\($0)" }, "\(mode)")
        }
    }

    @Test("(h) Hybrid fuses before the frame drop; CorpusOnly filters the lane lists first")
    func hybridFusesBeforeTheFrameDrop() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await hybridFusesBeforeTheFrameDropBody() }
    }

    private func hybridFusesBeforeTheFrameDropBody() async throws {
        let (kit, handle) = try await open()
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        var ids: [String] = []
        for content in ["needle needle needle", "needle good", "needle good thing"] {
            let drawer = try await kit.capture(handle, frame(content, room: "filter-room"), now: Self.t0.addingTimeInterval(TimeInterval(ids.count)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        func run(_ mode: GLKRecallMode) async throws -> [String] {
            let result = try await kit.recall(handle, GLKRecallRequest(
                frame: RecallFrame(filterChain: [.unconfirmed, .contentMatches("good")], hydrationLevel: .full,
                                   ordering: .byEventTimeDesc),
                mode: mode, scoring: .raw, limit: 2, fallback: .allowDegraded,
                queryText: "needle", origin: .internal), now: Self.t0.addingTimeInterval(3_600))
            return labelled(result, ids).map(\.0)
        }
        // Hybrid takes the top two of the fused lists, then drops the row the
        // frame excludes (d0, the BM25 leader); CorpusOnly removes it first.
        #expect(try await run(.hybrid) == ["d1"])
        #expect(try await run(.corpusOnly) == ["d1", "d2"])
    }
}
