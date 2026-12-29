// RecallLateHydrationAgreementTests+BodyReads.swift
// RecallLateHydrationAgreementTests: cases (a)-(c), returned-row body reads, the body tie-break and the pre-cap pool (suite declared in RecallLateHydrationAgreementTests.swift).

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
    // MARK: (a)

    @Test("(a) graph_lane UnionBest MatrixAware structured question: [d1, d0], both with bodies")
    func unionBestStructuredReturnsBodies() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await unionBestStructuredReturnsBodiesBody() }
    }

    private func unionBestStructuredReturnsBodiesBody() async throws {
        let (kit, handle) = try await open()
        let a = try await kit.capture(handle, frame("locus-hit-A", room: "wing-A"), now: Self.t0)
        let b = try await kit.capture(handle, frame("tunnel-neighbor-B", room: "wing-B"), now: Self.t0.addingTimeInterval(1))
        let estate = try await kit.estate(for: handle)
        _ = try await estate.capture(TunnelCaptureFrame(
            sourceWing: "wing-A", sourceRoom: "wing-A", targetWing: "wing-B", targetRoom: "wing-B",
            label: "graph-lane-link", addedBy: "graph-lane-tests",
            sourceDrawerId: a.id, targetDrawerId: b.id, kind: .references), now: Self.t0.addingTimeInterval(2))
        let result = try await kit.recall(handle, request(
            mode: .unionBest, scoring: .matrixAware, level: .structured, limit: 20, query: "locus-hit-A"), now: Self.t0.addingTimeInterval(3_600))
        let hits = labelled(result, [a.id, b.id])
        #expect(hits.map(\.0) == ["d1", "d0"])
        #expect(hits.map(\.1) == [true, true], "a .structured unionBest recall returns the selected rows' bodies")
        #expect(result.hits.map { $0.drawer?.content } == ["tunnel-neighbor-B", "locus-hit-A"])
    }

    // MARK: (b)

    // slow: the complete 200-row cross-port ledger pins body-tied ranks through d180 across both modes and hydration levels.
    @Test("(b) span ledger CorpusOnly and Hybrid Raw, structured and bitmapOnly, question: BM25 ties ordered by body, no bodies")
    func corpusOnlyStructuredTiesOrderByBody() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await corpusOnlyStructuredTiesOrderByBodyBody() }
    }

    private func corpusOnlyStructuredTiesOrderByBodyBody() async throws {
        let (kit, handle) = try await open()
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
        for mode in [GLKRecallMode.corpusOnly, .hybrid] {
            for level in [HydrationLevel.structured, .bitmapOnly] {
                let result = try await kit.recall(handle, request(
                    mode: mode, scoring: .raw, level: level, limit: 10, query: "ledger reconciled clerk"), now: Self.t0.addingTimeInterval(3_600))
                let hits = labelled(result, ids)
                #expect(hits.map(\.0) == ["d0", "d108", "d144", "d180", "d36", "d72", "d100", "d136", "d172", "d28"],
                        "\(mode) \(level): two BM25 ties (486, 465), each ordered by body text")
                #expect(hits.allSatisfy { !$0.1 }, "\(mode) \(level): the rows carry no body")
            }
        }
    }

    // MARK: (c)

    @Test("(c) anti-similar UnionBest MatrixAware question over the uncapped pool, bitmapOnly and full")
    func unionBestBitmapOnlyTieBreakReadsTiedBodies() async throws {
        try await DrawerIDMint.withSequentialDrawerIDs { try await unionBestBitmapOnlyTieBreakReadsTiedBodiesBody() }
    }

    private func unionBestBitmapOnlyTieBreakReadsTiedBodiesBody() async throws {
        let (kit, handle) = try await open()
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: WordCountAngleProvider(modelID: "minilm-v6"))])
        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        var ids: [String] = []
        for i in 0..<80 {
            let content = "doc\(i) " + Array(repeating: "word", count: i + 1).joined(separator: " ")
            let drawer = try await kit.capture(handle, frame(content, room: "recall-shape-antisim-tests"), now: Self.t0.addingTimeInterval(TimeInterval(ids.count)))
            ids.append(drawer.id)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            let engram = try await corpus.embed(content)
            try await vectorStore.addVector(itemID: drawer.id, engram: engram, modelID: modelID,
                                            modelVersion: "1.0", filedAt: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        // The pool holds every lane's proposals before the caps (80 rows
        // here, GENIUSLOCUSKIT_SPEC "Pool ceiling"). The rows a cap cut have
        // no source bit and score 0, so the MMR's 2N view takes some of them
        // for diversity and the tie at the cut is at 0: no break inside 4N
        // and rows remain, so the determinate prefix above the tie group is
        // returned and `tie.nonDeterminate` recorded (SPEC 1.50.0).
        let bitmapOnly = try await kit.recall(handle, request(
            mode: .unionBest, scoring: .matrixAware, level: .bitmapOnly, limit: 10, query: "queryword"), now: Self.t0.addingTimeInterval(3_600))
        let bitmapHits = labelled(bitmapOnly, ids)
        #expect(bitmapHits.map(\.0) == ["d0", "d1", "d2", "d3", "d4", "d5", "d6"] + (10...27).map { "d\($0)" } + ["d7", "d64"])
        #expect(bitmapHits.allSatisfy { !$0.1 }, "a .bitmapOnly recall returns no bodies")
        #expect(bitmapOnly.degradedStages.contains("tie.nonDeterminate"))
        // The same question at `.full`: the MMR reads the pool's bodies.
        let full = try await kit.recall(handle, request(
            mode: .unionBest, scoring: .matrixAware, level: .full, limit: 10, query: "queryword"), now: Self.t0.addingTimeInterval(3_600))
        let fullHits = labelled(full, ids)
        #expect(fullHits.map(\.0) == ["d0", "d11", "d20", "d32", "d43", "d54", "d10", "d12", "d13", "d14", "d15", "d16",
                                      "d17", "d21", "d22", "d23", "d24", "d25", "d26", "d27", "d30", "d31", "d33", "d34",
                                      "d35", "d36", "d37", "d40", "d41", "d42", "d44", "d45", "d46", "d47", "d50", "d51"])
        #expect(fullHits.allSatisfy { $0.1 }, "a .full recall returns every body")
    }
}
