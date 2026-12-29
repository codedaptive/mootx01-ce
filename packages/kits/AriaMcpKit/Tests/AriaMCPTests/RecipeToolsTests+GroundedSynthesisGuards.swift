// RecipeToolsTests+GroundedSynthesisGuards.swift: moot_synthesize guards: provenance-restricted rows, all-stopword queries, the grounding-terms contract.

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

    /// `moot_synthesize` silently removes provenance-restricted rows from the
    /// synthesis pool. A mixed estate (1 normal + 1 provenance-restricted row)
    /// must expose only the normal row in structuredContent.data.results.
    /// Unlike `moot_memory_search`, synthesis emits no redaction marker.
    @Test func testSynthesizeDoesNotExposeProvenanceSensitiveRows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "gs-prov"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Capture the normal row directly so we can set provenanceSensitivity.
        // moot_file_memory routes through the MCP capture path which does not
        // expose the provenance sensitivity parameter; direct kit.capture is
        // the correct harness surface for provenance gate tests.
        _ = try await kit.capture(handle, CaptureFrame(
            content: "classified aardvark synthesis normaltoken",
            channel: .typed,
            room: "prov-gate-test",
            latticeAnchor: .udc("004"),
            addedBy: "aria-mcp-tests",
            embeddingModelID: "test-model-v1",
            provenanceSensitivity: .normal,
            subject: "normaltoken aardvark synthesis"), now: Self.fixtureCaptureInstant)

        // Capture the provenance-restricted row.
        _ = try await kit.capture(handle, CaptureFrame(
            content: "classified aardvark synthesis restrictedtoken",
            channel: .typed,
            room: "prov-gate-test",
            latticeAnchor: .udc("004"),
            addedBy: "aria-mcp-tests",
            embeddingModelID: "test-model-v1",
            provenanceSensitivity: .restricted,
            subject: "restrictedtoken aardvark synthesis"), now: Self.fixtureCaptureInstant)

        let result = try await dispatcher.dispatch(
            name: "moot_synthesize",
            arguments: .object(["filter": .string("unconfirmed")]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)

        let data = try #require(structuredData(result), "structuredContent.data must be present")
        let results = try #require(data["results"]?.arrayValue, "data.results must be present")

        // Only the normal row feeds synthesis — provenance gate removes the
        // restricted row before the synthesizer runs. Exactly 1 result.
        #expect(results.count == 1,
                "only the normal row must reach synthesis; got \(results.count) results")

        // The normal row's subject must appear in the results; the restricted one must not.
        let subjects = results.compactMap {
            $0.objectValue?["subject"]?.stringValue
        }
        #expect(subjects.contains(where: { $0.contains("normaltoken") }),
                "normal row content must appear in results; got subjects: \(subjects)")
        #expect(!subjects.contains(where: { $0.contains("restrictedtoken") }),
                "provenance-restricted content must not appear in results; got subjects: \(subjects)")
    }

    /// A cue that grounds on nothing (all stopwords, e.g. "what did they do") is
    /// refused with an `invalid_argument` envelope rather than answered from the
    /// whole estate: a caller who sent a cue must never receive an unscoped estate
    /// digest.
    @Test
    func groundedSynthesisAllStopwordQueryIsRefusedAsInvalidArgument() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "gse-envelope"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_synthesize",
            arguments: .object(["query": .string("what did they do")]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == true,
                "a cue of nothing but stopwords must be refused, not answered from the whole estate")
        let code = obj["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]?.stringValue
        #expect(code == "invalid_argument",
                "the refusal must tell the caller the cue was theirs to fix; got \(code ?? "nil")")
    }

    /// The term extractor's contract, pinned so both ports cannot drift:
    /// stopwords and short fragments drop, digit-bearing short tokens stay,
    /// tokens lowercase and dedupe in first-appearance order, cap at 12.
    @Test func testGroundingTermsContract() {
        // Stopwords and 2-char fragments drop; content words survive lowercased.
        #expect(RecipeTools.groundingTerms(from: "What did Melanie buy at Trader Joe's?")
            == ["melanie", "buy", "trader", "joe"])
        // Digit-bearing short tokens are distinctive and survive.
        #expect(RecipeTools.groundingTerms(from: "was it 46 or 3b") == ["46", "3b"])
        // Dedupe preserves first-appearance order.
        #expect(RecipeTools.groundingTerms(from: "carbon Carbon CARBON life")
            == ["carbon", "life"])
        // All-stopword input yields no terms (the dispatch layer rejects it).
        #expect(RecipeTools.groundingTerms(from: "what did they do").isEmpty)
        // Cap at 12 terms.
        let long = (1...20).map { "uniqueterm\($0)" }.joined(separator: " ")
        #expect(RecipeTools.groundingTerms(from: long).count == 12)
    }
}
