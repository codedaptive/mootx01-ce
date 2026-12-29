// RecipeToolsTests+GroundedSynthesis.swift: moot_synthesize dispatch: the returned context and cue ranking.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension RecipeToolsTests {

    // MARK: - grounded_synthesis dispatch

    /// v2 synthesize routes through AriaV2Orchestration; result is in
    /// structuredContent.data: { summary, results, cues }.
    /// compactText = "moot_synthesize completed for selected estate UUID."
    @Test func testGroundedSynthesisDispatchReturnsContext() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "gs"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // File three memories through the AI-client surface.
        for text in [
            "carbon chemistry of organic compounds",
            "carbon based biochemistry of life",
            "quantum mechanics fundamentals",
        ] {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: fileArgs(content: text))
        }

        let result = try await dispatcher.dispatch(
            name: "moot_synthesize",
            arguments: .object(["filter": .string("unconfirmed")]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)

        // v2 compactText confirms the operation completed.
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("moot_synthesize"), "compactText must name the operation; got: \(text)")

        // structuredContent.data.results — the ranked synthesis pool.
        let data = try #require(structuredData(result), "structuredContent.data must be present")
        let results = try #require(data["results"]?.arrayValue, "data.results must be present")
        #expect(results.count >= 1, "synthesis must return at least one memory from a non-empty estate")

        // summary must be populated when the estate has content.
        let summary = try #require(data["summary"]?.stringValue, "data.summary must be present")
        #expect(!summary.isEmpty, "summary must be non-empty for a seeded estate")
    }

    /// `query` grounds the synthesis through BOTH hybrid lanes: the lexical
    /// cue lane ranks term-matching memories first, and the scored lane
    /// (BM25 + vector, high-recall) may admit non-matching rows BELOW them
    /// up to the cap. The cues appear in structuredContent.data.cues, and the
    /// cue-relevant memories must LEAD the results array — grounding is a
    /// ranking guarantee, not a hard exclusion.
    @Test func testGroundedSynthesisQueryRanksCueMatchesFirst() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "gsq"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // File three memories: two carbon-related, one unrelated.
        var carbonIDs: [String] = []
        for text in [
            "carbon chemistry of organic compounds",
            "carbon based biochemistry of life",
            "quantum mechanics fundamentals",
        ] {
            let r = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: fileArgs(content: text))
            let t = r.objectValue?["content"]?.arrayValue?.first?
                .objectValue?["text"]?.stringValue ?? ""
            let id = t.split(separator: "\n").first?
                .split(separator: " ").last.map(String.init) ?? ""
            if text.contains("carbon") { carbonIDs.append(id) }
        }

        let result = try await dispatcher.dispatch(
            name: "moot_synthesize",
            arguments: .object([
                "query": .string("carbon compounds"),
                "filter": .string("unconfirmed"),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)

        let data = try #require(structuredData(result), "structuredContent.data must be present")

        // data.cues: the extracted query terms (lower-case split tokens).
        // v2 lower provider splits on non-letter/number; "carbon" and "compounds" are present.
        if let cues = data["cues"]?.arrayValue?.compactMap({ $0.stringValue }) {
            #expect(cues.contains("carbon"),
                    "data.cues must contain 'carbon' from the query; got: \(cues)")
            #expect(cues.contains("compounds"),
                    "data.cues must contain 'compounds' from the query; got: \(cues)")
        }

        // The first result must be one of the cue-matched (carbon) memories —
        // the two-lane fusion must never let a zero-term-match row outrank a term match.
        let results = try #require(data["results"]?.arrayValue, "data.results must be present")
        let firstID = results.first?.objectValue?["memory_id"]?.stringValue ?? ""
        #expect(carbonIDs.contains(firstID),
                "first result must be a cue-matched (carbon) memory; got id: \(firstID)")
    }

    /// Ranking is driven by cue-term relevance, not recency. File 5 memories:
    /// the OLDEST contains distinctive answer terms; 4 newer memories share a
    /// generic word. The answer memory must appear in structuredContent.data.results
    /// with cue-relevance ranking; recency alone would evict it.
    @Test func testGroundedSynthesisCueRankingBringsOldAnswerToTop() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "gsrank"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // File the answer memory FIRST (oldest). Contains four distinctive terms
        // that uniquely identify it. "daguerreotype" appears in this drawer only —
        // none of the 4 generic grocery drawers contain it.
        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: fileArgs(content: "daguerreotype vintage cameras photography collection"))

        // File 4 newer memories. Each contains the generic word "collection"
        // (passes the contentMatches filter) plus unrelated content.
        for i in 1...4 {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: fileArgs(content: "grocery store shopping collection item \(i)"))
        }

        // Query with distinctive terms + generic term. The cue terms "daguerreotype",
        // "vintage", "cameras" must lift the answer memory above the generic
        // "collection"-only matches in the ranked results.
        let result = try await dispatcher.dispatch(
            name: "moot_synthesize",
            arguments: .object([
                "query": .string("daguerreotype vintage cameras collection"),
                "filter": .string("unconfirmed"),
                "limit": .integer(3),
            ]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)

        let data = try #require(structuredData(result), "structuredContent.data must be present")
        let results = try #require(data["results"]?.arrayValue, "data.results must be present")

        // The answer drawer must appear in the results. Its subject and excerpt contain
        // "daguerreotype" — a term that does NOT appear in any of the 4 generic drawers.
        // If cue ranking works, this drawer wins against pure-recency ordering; if not,
        // the 3 most-recent generic drawers fill the cap-3 output and this assertion fails.
        let foundDistinctiveAnswer = results.contains(where: {
            $0.objectValue?["subject"]?.stringValue?.contains("daguerreotype") == true ||
            $0.objectValue?["excerpt"]?.stringValue?.contains("daguerreotype") == true
        })
        #expect(foundDistinctiveAnswer,
                "answer drawer with distinctive term 'daguerreotype' must appear in cue-ranked results; recency alone would evict it; got \(results.count) results")
    }
}
