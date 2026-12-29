// Scoped recall on an estate with drawers and facts but no registered Corpus
// (ARIA_MCP_SPEC 4.3: the scope comes from the cue's corpus hits, facts, fact
// sources and tunnel far-ends). The cue's corpus lane is unavailable, which
// reads as no cue hits; the fact path still seeds the scope, and the estate's
// newest rows never stand in for cue hits. The Rust twin is
// `rust/tests/integration/scoped_recall/no_corpus_scope.rs`.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import CognitionKit
@testable import GeniusLocusKit

/// Capture-order anchor: the fact source is filed at it, the unreached drawer an hour later,
/// and the recall runs ten seconds after that.
private let t0 = Date(timeIntervalSince1970: 1_700_000_000)

extension ScopedRecallTests {
    @Test("with no Corpus the scope comes from the fact path, never the newest rows")
    func noCorpusScopeComesFromFacts() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        guard case .new(let newDatabase) = try await EstateDatabaseClassifier.classify(storage: storage) else {
            Issue.record("fresh InMemory storage did not classify as new")
            return
        }
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "scoped-recall-no-corpus"),
            params: EstateProvisionParams(
                estateName: "Scoped Recall No Corpus Estate", kind: .locusOnly,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: t0)
        defer { Task { try? await kit.close(handle) } }
        // A LocusOnly estate is wired with no Corpus (a `.glk` one always gets
        // one at provision). The span rows the fact reads need a VectorStore,
        // so one is registered; no Corpus is.
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
        await kit.registerVectorStore(VectorStore(storage: vectorStorage), for: handle)
        await kit.registerSpanEncoder(KeywordEncoder(), for: handle)

        func capture(_ content: String, now: Date) async throws -> LocusKit.Drawer {
            try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "r",
                latticeAnchor: .udc("000"), addedBy: "scoped-recall-tests",
                embeddingModelID: "test-model-v1", wing: "w"), now: now)
        }
        // The seed fact's source: [0, 0, 1, 1] normalised, cosine 0.707 with
        // the fact's subject half, so it is also the fact's best memory.
        let source = try await capture("Bruno Petrov said the aunt email address is aunt@example.com", now: t0)
        // Shares the question's words, is newer than the source, and no fact
        // reaches it: [0, 0, 0, 1], cosine 0 with both fact halves.
        let newest = try await capture("the aunt email address was copied onto a new card", now: t0.addingTimeInterval(3600))
        _ = try await kit.captureKGFact(
            handle, subject: "Bruno Petrov", predicate: "keeps", object: "a kayak",
            sourceDrawerID: source.id, addedBy: "scoped-recall-tests", now: t0)
        var batches = 0
        while batches < 8, try await kit.runSpanEncodeBatch(handle: handle, now: t0) > 0 { batches += 1 }
        #expect(batches < 8, "the span debt drains")

        // Recall after the newest capture, so the newest row is visible and
        // its absence is the recipe's doing.
        let matches = try await ScopedRecall.run(
            kit: kit, handle: handle, cue: "Bruno Petrov", query: "aunt email address",
            filter: .unconfirmed, wing: "", limit: 10, factMatches: 1, now: t0.addingTimeInterval(3610))
        #expect(matches.map(\.id) == [source.id], "the scope is the seed fact's source alone")
        #expect(matches.first { $0.id == source.id }?.source == "fact",
                "the source enters as a fact source, not a cue hit")
        #expect(!matches.contains { $0.id == newest.id }, "the newest row no fact reaches never enters")
    }
}
