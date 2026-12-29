// SignalOnlyRecallTests+Contract.swift
// SignalOnlyRecallTests: the P01 contract cases over the seeded estate (suite and fixtures declared in SignalOnlyRecallTests.swift).

import Foundation
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension SignalOnlyRecallTests {

    @Test("signal scope decoding rejects extra keys and round-trips every valid scope")
    func strictScopeWireContract() throws {
        let fixture = try P01Fixture.load()
        let expected: [SignalScope] = [.estate, .wing("wing-1"), .room("room-1")]
        #expect(fixture.valid_scope_json.count == expected.count)
        for (json, scope) in zip(fixture.valid_scope_json, expected) {
            let decoded = try JSONDecoder().decode(SignalScope.self, from: Data(json.utf8))
            #expect(decoded == scope)
            let roundTrip = try JSONDecoder().decode(SignalScope.self, from: JSONEncoder().encode(decoded))
            #expect(roundTrip == scope)
        }
        for json in fixture.invalid_scope_json {
            #expect(throws: (any Error).self, "malformed scope must reject: \(json)") {
                _ = try JSONDecoder().decode(SignalScope.self, from: Data(json.utf8))
            }
        }
    }

    @Test("RI supplies a source absent from the lexical head; excluded providers never run")
    func independentCandidatesAndProviderExclusion() async throws {
        let seed = try await seed()
        let f = seed.fixture
#if DEBUG
        await seed.corpus._testResetBM25QueryInvocationCount()
#endif
        let lexical = try await seed.corpus.bm25TopKBySource(query: f.query, limit: 1)
        #expect(lexical.first?.sourceID == seed.ids[f.expected.lexical_first])
        #expect(!lexical.contains { $0.sourceID == seed.ids[f.expected.outside_lexical_head] })
#if DEBUG
        #expect(await seed.corpus._testBM25QueryInvocationCount() == 1,
                "the lexical positive control must reach the BM25 invocation counter")
        await seed.corpus._testResetBM25QueryInvocationCount()
        #expect(await seed.corpus._testBM25QueryInvocationCount() == 0)
#endif
        seed.calls.reset()
        let result = try await seed.kit.querySignal(seed.handle, request(seed))
#if DEBUG
        #expect(await seed.corpus._testBM25QueryInvocationCount() == 0,
                "selected RI must bypass BM25 execution, not only discard lexical hits")
#endif
        let expectedText = f.sources.first { $0.key == f.expected.dense_first }?.text
        #expect(result.resultKind == "sources")
        #expect(result.items.first?.id == seed.ids[f.expected.dense_first])
        #expect(result.items.first?.content == expectedText)
        #expect(result.readReceipt.availability == "available")
        #expect(result.readReceipt.candidateOrigin == f.expected.candidate_origin)
        #expect(result.readReceipt.resolvedModelID == f.model)
        #expect(result.readReceipt.representation == f.expected.representation)
        #expect(result.readReceipt.fallback == f.expected.fallback)
        #expect(seed.calls.count("\(f.model).float") == f.expected.selected_float_calls)
        for key in ["\(f.model).binary", "\(f.excluded_model).float", "\(f.excluded_model).binary", "graph", "arctic", "span-rows", "minilm-score"] {
            #expect(seed.calls.count(key) == f.expected.excluded_provider_calls, "excluded stage \(key) ran")
        }
        let control = try await seed.kit.recall(seed.handle, ordinaryRerank(seed), now: testSupportEstateInstant.addingTimeInterval(3_600))
        #expect(control.crossEncoder?.status == .applied)
        #expect(seed.calls.count("minilm-score") > 0, "registered scorer spy must be reachable by the positive control")
#if DEBUG
        #expect(await seed.corpus._testBM25QueryInvocationCount() > 0,
                "the same warmed index remains observable through ordinary recall")
#endif
        try await seed.kit.close(seed.handle)
    }

#if MOOTX01_CROSS_ENCODER
    @Test("selected RI never cold-loads MiniLM; ordinary explicit reranking does")
    func selectedSignalNeverLoadsPairScorer() async throws {
        let seed = try await seed(registerScorer: false)
        let calls = seed.calls
        await seed.kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: URL(fileURLWithPath: "/test-model")))
        await seed.kit.installPairScorerMaker { _, _, _ in
            calls.record("minilm-factory")
            return P01PairScorer(calls: calls)
        }
        let result = try await seed.kit.querySignal(seed.handle, request(seed))
        #expect(!result.items.isEmpty)
        #expect(seed.calls.count("minilm-factory") == 0)
        #expect(seed.calls.count("minilm-score") == 0)
        #expect(await seed.kit.isPairScorerRegistered(for: seed.handle) == false)
        let control = try await seed.kit.recall(seed.handle, ordinaryRerank(seed), now: testSupportEstateInstant.addingTimeInterval(3_600))
        #expect(control.crossEncoder?.status == .applied)
        #expect(seed.calls.count("minilm-factory") == 1)
        #expect(seed.calls.count("minilm-score") > 0)
        try await seed.kit.close(seed.handle)
    }
#endif

    @Test("scope restriction precedes top-k; the closer private source does not consume the result budget")
    func authorizedScopeBeforeLimit() async throws {
        let seed = try await seed()
        // The nearest estate-wide vector belongs to Private. A budget of one
        // forces authorization before candidate selection: post-filtering an
        // estate-wide top-one yields an empty page and must fail this assertion.
        let result = try await seed.kit.querySignal(seed.handle, request(seed, budget: 1))
        let expectedID = try #require(seed.ids[seed.fixture.expected.dense_first])
        #expect(result.items.map(\.id) == [expectedID])
        #expect(!result.items.contains { $0.id == seed.ids["out-of-scope"] })
        let empty = try await seed.kit.querySignal(seed.handle, request(seed, wing: "no-such-authorized-wing"))
        #expect(empty.items.isEmpty)
        try await seed.kit.close(seed.handle)
    }

    @Test("published RI generation excludes old vectors before and during backfill")
    func generationCoherenceDuringBackfill() async throws {
        let fixture = try P01Fixture.load()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "p01-generation-owner")
        let estateStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: estateStorage, owner: owner, now: now)
        let handle = try await kit.open(storage: estateStorage, owner: owner, now: now)
        let corpus = try await attachedCorpus(
            kit, handle, models: [.randomIndexing(provider: RandomIndexingProvider())])
        var bodies: [String: String] = [:]
        for source in fixture.sources {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: source.text, channel: .typed, room: "p01-generation",
                latticeAnchor: .udc("000"), addedBy: "p01-tests", embeddingModelID: fixture.model,
                wing: source.wing), now: now.addingTimeInterval(TimeInterval(bodies.count)))
            bodies[drawer.id] = source.text
            try await corpus.indexContent(id: drawer.id, now: now)
        }
        try await corpus.reindex(now: now)
        try await kit.registerCorpus(corpus, for: handle)
        let coverage = CorpusProviderCoverageStore(storage: estateStorage)
        let oldGeneration = try #require(await corpus.providerGenerations().first { $0.modelID == fixture.model }?.basisDigest)
        #expect(try await coverage.coveredContentIDs(modelID: fixture.model, basisDigest: oldGeneration) == Set(bodies.keys))
        func selected(_ query: String) -> SignalReadRequest {
            .init(query: query, signal: .init(kind: .dense, model: fixture.model_alias, scope: .estate),
                  mode: "only", filter: .unconfirmed, limit: 50, budget: 50)
        }
        let baseline = try await kit.querySignal(handle, selected(fixture.query))
        #expect(!baseline.items.isEmpty)
        #expect(baseline.readReceipt.generation == oldGeneration)

        // Capture an active drawer without indexing it: training reads every active
        // drawer, so the changed population forces a genuine native basis publication
        // while all saved vectors still belong to the old basis. No coverage is
        // manufactured by this test.
        _ = try await kit.capture(handle, CaptureFrame(
            content: "Retry jobs enter a new maritime logistics context with harbors cargo vessels and tides.",
            channel: .typed, room: "p01-generation", latticeAnchor: .udc("000"), addedBy: "p01-tests",
            embeddingModelID: fixture.model), now: now.addingTimeInterval(TimeInterval(bodies.count)))
        let generations = try await corpus.trainTrainableSlots(now: now.addingTimeInterval(1), force: true)
        let newGeneration = try #require(generations[fixture.model])
        #expect(newGeneration != oldGeneration, "native training must publish a different basis for this regression")
        #expect(try await coverage.coveredContentIDs(modelID: fixture.model, basisDigest: newGeneration).isEmpty)
        let beforeBackfill = try await kit.querySignal(handle, selected(fixture.query))
        #expect(beforeBackfill.items.isEmpty, "old-basis vectors must not be returned under a newly published generation")
        #expect(beforeBackfill.readReceipt.availability != "available")

        // Exercise the existing crash boundary after one real backfill commit.
        // batchSize is a chunk size, so a fault is necessary to leave partial work.
        enum PlannedStop: Error { case afterFirstCoverage }
        await corpus._armBackfillFaultHook { phase, index in
            if case .afterCoverage = phase, index == 0 { throw PlannedStop.afterFirstCoverage }
        }
        do {
            _ = try await corpus.backfillProviderCoverage(now: now.addingTimeInterval(2), batchSize: 1, parallelism: 1)
            Issue.record("the planned partial-backfill boundary was not reached")
        } catch PlannedStop.afterFirstCoverage {
            // The vector and its generation coverage were committed together.
        }
        await corpus._armBackfillFaultHook(nil)
        let currentIDs = try await coverage.coveredContentIDs(modelID: fixture.model, basisDigest: newGeneration)
        #expect(currentIDs.count == 1)
        let currentID = try #require(currentIDs.first)
        let currentBody = try #require(bodies[currentID])
        let partial = try await kit.querySignal(handle, selected(currentBody))
        #expect(Set(partial.items.map(\.id)) == currentIDs,
                "partial availability must include current-basis evidence and exclude every stale-basis source")
        #expect(partial.readReceipt.generation == newGeneration)
        #expect(partial.readReceipt.availability == "available")
        #expect(partial.readReceipt.coverage.complete == false)
        try await kit.close(handle)
    }

    @Test("missing RI is unavailable even though lexical and locus sources exist")
    func noFallbackWhenMissing() async throws {
        let seed = try await seed(registerCorpus: false)
        let result = try await seed.kit.querySignal(seed.handle, request(seed))
        #expect(result.items.isEmpty)
        #expect(result.readReceipt.availability == "missing")
        #expect(result.readReceipt.fallback == "none")
        #expect(result.readReceipt.appliedSignal == nil)
        #expect(seed.calls.count("graph") == 0)
        #expect(seed.calls.count("arctic") == 0)
        try await seed.kit.close(seed.handle)
    }

    @Test("unsupported model never silently selects another available model")
    func unsupportedModelDoesNotExecute() async throws {
        let seed = try await seed()
        let result = try await seed.kit.querySignal(seed.handle, request(seed, model: "not-a-supported-signal"))
        #expect(result.items.isEmpty)
        #expect(result.readReceipt.availability == "unsupported")
        #expect(result.readReceipt.appliedSignal == nil)
        #expect(result.readReceipt.fallback == "none")
        #expect(seed.calls.count("\(seed.fixture.model).float") == 0)
        #expect(seed.calls.count("\(seed.fixture.excluded_model).float") == 0)
        try await seed.kit.close(seed.handle)
    }

    @Test("invalid explicit modes fail before providers execute")
    func invalidModes() async throws {
        let seed = try await seed()
        for mode in seed.fixture.invalid_modes {
            await #expect(throws: (any Error).self) {
                _ = try await seed.kit.querySignal(seed.handle, request(seed, mode: mode))
            }
        }
        #expect(seed.calls.count("\(seed.fixture.model).float") == 0)
        #expect(seed.calls.count("\(seed.fixture.excluded_model).float") == 0)
        try await seed.kit.close(seed.handle)
    }
}
