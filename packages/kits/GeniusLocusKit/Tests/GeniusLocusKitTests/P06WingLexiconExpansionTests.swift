import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("P06 wing lexicon expansion")
struct P06WingLexiconExpansionTests {
    @Test func expansionIsOptInBoundedAndGenerationTagged() {
        let query = "server timeout"
        let neighbours = [
            "server": [PPMINeighbour(termID: "service", score: 0.8),
                        PPMINeighbour(termID: "backend", score: 0.8),
                        PPMINeighbour(termID: "low", score: 0.1)],
            "timeout": [PPMINeighbour(termID: "service", score: 0.9),
                         PPMINeighbour(termID: "slow", score: 0.7)],
        ]
        let disabled = WingLexiconExpansion.expand(query: query, neighbours: neighbours,
            generation: "g-17")
        #expect(disabled.text == query)
        #expect(disabled.addedTerms.isEmpty)
        #expect(disabled.generation == nil)

        let bounded = WingLexiconExpansion.expand(query: query, neighbours: neighbours,
            generation: "g-17", maxTerms: 2, maxUTF8Bytes: 64)
        #expect(bounded.text == "server timeout service backend")
        #expect(bounded.addedTerms == ["service", "backend"])
        #expect(bounded.generation == "g-17")

        let byteBounded = WingLexiconExpansion.expand(query: query, neighbours: neighbours,
            generation: "g-17", maxTerms: 8, maxUTF8Bytes: query.utf8.count + 1)
        #expect(byteBounded.text == query)
        #expect(byteBounded.addedTerms.isEmpty)
        #expect(byteBounded.generation == nil)
    }

    @Test func publicWingNeighborAndExpandedRecallRetrieveAQueryMiss() async throws {
        let now = Date(timeIntervalSince1970: 1_790_000_100)
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "p06-lexicon-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        // Match the Rust fixture: sparse recall is registered without an unrelated
        // vector frontier, so the added neighbor must actually supply the hit.
        try await kit.registerCorpus(corpus, for: handle)
        let sources = [
            ("timeout latency issue", "train-a"),
            ("timeout latency issue", "train-b"),
            ("timeout latency issue", "train-c"),
            ("latency incident beacon", "expanded-only-target"),
        ]
        var targetID: String?
        for (i, (text, key)) in sources.enumerated() {
            let drawer = try await kit.capture(handle, CaptureFrame(content: text, channel: .typed,
                room: "p06-lexicon", latticeAnchor: .udc("000"), addedBy: "p06-tests",
                embeddingModelID: "deterministic", wing: "Engineering"), now: now.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: now)
            if key == "expanded-only-target" { targetID = drawer.id }
        }
        try await kit.awaitEncodeDrain(for: handle)
        let target = try #require(targetID)
        let wings = try await kit.scopedLSAWings(handle)
        let wingID = try #require(wings.first(where: { $0.name == "Engineering" })?.id)
        let built = try await kit.rebuildWingLexicon(handle, wingID: wingID, now: now)
        #expect(built.completed && built.newGeneration != nil)
        let neighbors = try await kit.queryWingLexicon(handle, wingID: wingID, term: "timeout")
        #expect(neighbors.readReceipt.availability == "available")
        #expect(neighbors.items.contains { $0.id == "latency" })

        let frame = RecallFrame(filterChain: [.unconfirmed, .inWing("Engineering")],
            hydrationLevel: .structured, ordering: .byEventTimeDesc)
        let ordinaryRequest = GLKRecallRequest(frame: frame, mode: .corpusOnly, scoring: .raw,
            limit: 20, fallback: .failClosed, queryText: "timeout", origin: .internal)
        let ordinary = try await kit.recall(handle, ordinaryRequest, now: now)
        #expect(!ordinary.hits.contains { $0.id == target })
        let defaultExpansion = try await kit.recallWithWingLexicon(handle, request: ordinaryRequest,
            wingID: wingID, now: now)
        #expect(defaultExpansion.hits.map(\.id) == ordinary.hits.map(\.id))

        let expanded = try await kit.recallWithWingLexicon(handle, request: ordinaryRequest,
            wingID: wingID, maxExpansionTerms: 32, maxUTF8Bytes: 128, now: now)
        #expect(expanded.hits.contains { $0.id == target },
            "Q05 expanded recall must retrieve the source only indexed under its stored neighbor term")
    }
}
