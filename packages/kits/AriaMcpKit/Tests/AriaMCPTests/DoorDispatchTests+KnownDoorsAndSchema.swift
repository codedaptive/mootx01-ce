// DoorDispatchTests+KnownDoorsAndSchema.swift: known door values succeed, door overrides scoring, control-line order, and the door schema property (C, D and E).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension DoorDispatchTests {

    // MARK: - C. Known door values (explicit scoring rawValues) succeed

    @Test func doorRrfSucceeds() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        try await fileMemory(content: "door-rrf-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("door-rrf-test"),
                "door": .string("rrf"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "door=rrf must be accepted and succeed")
    }

    @Test func doorMatrixAwareSucceeds() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        try await fileMemory(content: "door-matrixAware-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("door-matrixAware-test"),
                "door": .string("matrixAware"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "door=matrixAware must be accepted and succeed")
    }

    @Test func doorRawSucceeds() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        try await fileMemory(content: "door-raw-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("door-raw-test"),
                "door": .string("raw"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "door=raw must be accepted and succeed")
    }

    // MARK: - D. door overrides scoring when both present
    //
    @Test func doorOverridesScoringWhenBothPresent() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        try await fileMemory(content: "door-overrides-scoring-test", location: "test", dispatcher: dispatcher)
        // door=rrf wins; scoring=matrixAware is superseded. The rrf path on
        // unionBest records "unionBest.rrf" in degraded_stages, proving the
        // door arg was applied (not the scoring arg).
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("door-overrides-scoring-test"),
                "door": .string("rrf"),
                "scoring": .string("matrixAware"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "door=rrf + scoring=matrixAware must succeed (door takes precedence)")
        // Discriminating assertion: degraded retrieval in the response text proves
        // door=rrf won over scoring=matrixAware. If scoring won instead, the
        // matrixAware full-pipeline path runs cleanly with no degradation signal.
        // Control line (ARIA_MCP_INTERFACE.md §11.3): "retrieval: degraded — ...".
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        #expect(text.contains("retrieval: degraded — unionBest.rrf"),
                "door=rrf must win over scoring=matrixAware: response must show degraded retrieval naming the unionBest.rrf stage; got: \(text.prefix(200))")
    }

    // MARK: - D (ordering). discrimination: precedes retrieval: degraded in control-line order.

    /// When both the discrimination line (explain:true) and the degradation line
    /// (door=rrf → unionBest.rrf) appear in the same response, "discrimination:"
    /// MUST appear before "retrieval: degraded".
    ///
    /// This gate uses index comparison on the two substrings rather than two
    /// independent contains() checks. Two contains() checks cannot detect a
    /// swap; comparing the lower bounds of the two substring ranges can.
    ///
    /// Emission sites: AriaV2MemoryOperations — discrimination (under
    /// explain:true) first, then retrieval: degraded.
    @Test func controlLineOrderDiscriminationBeforeDegraded() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        // Six memories are needed so the locus-rank slope is narrow enough to
        // fire discrimination with door:rrf's .raw scoring path.
        //
        // Mechanics: without a registered corpus, only the locus lane fires.
        // Locus rank scores are (K-idx)/K (linearly decreasing). normalizeFinals
        // min-max scales them to [0, 1]; with N hits the normalized step is
        // 1/(N-1) and topGap = 1/(N-1). RecallDiscrimination.classify emits
        // .medium/.low only when topGap < HIGH_MARGIN (0.25), i.e. N-1 > 4,
        // i.e. N ≥ 6. With N=3 the normalized topGap is 0.5 → .high → silent.
        let seed = "ctrl-order-test seed equal"
        for _ in 0..<6 {
            try await fileMemory(content: seed, location: "lab", dispatcher: dispatcher)
        }

        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("ctrl-order-test"),
                "explain": .bool(true),
                "door": .string("rrf"),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""

        // Both control lines must be present; if either is missing the
        // underlying emission logic regressed independently of ordering.
        guard let discRange = text.range(of: "discrimination:"),
              let degradRange = text.range(of: "retrieval: degraded") else {
            Issue.record("Both control lines must appear (discrimination: and retrieval: degraded); got: \(text.prefix(400))")
            return
        }
        // Index comparison: discrimination: must precede retrieval: degraded.
        // A swap of the two emission blocks passes both contains() checks but
        // fails this comparison.
        #expect(discRange.lowerBound < degradRange.lowerBound,
                "discrimination: must appear before retrieval: degraded — emission order must match AriaV2MemoryOperations+Search.swift; got: \(text.prefix(400))")
    }

    // MARK: - E. Schema exposes door

    /// The moot_memory_search inputSchema must expose the `door` property so
    /// MCP clients can discover it. This is a schema-presence gate, not a
    /// routing test.
    @Test func schemaExposesDoorProperty() throws {
        let tools = ToolProjection.tools()
        guard let tool = tools.first(where: { $0.name == "moot_memory_search" }) else {
            Issue.record("moot_memory_search not found in tools()")
            return
        }
        let properties = tool.inputSchema.objectValue?["properties"]?.objectValue ?? [:]
        #expect(properties["door"] != nil,
                "moot_memory_search schema must include the door property")
    }

    /// The `door` property description must contain the word "guess" (the A1
    /// door family name) so calling AIs can discover the front-door behaviour.
    @Test func doorPropertyDescriptionMentionsGuess() throws {
        let tools = ToolProjection.tools()
        guard let tool = tools.first(where: { $0.name == "moot_memory_search" }) else {
            Issue.record("moot_memory_search not found in tools()")
            return
        }
        let properties = tool.inputSchema.objectValue?["properties"]?.objectValue ?? [:]
        guard let doorProp = properties["door"]?.objectValue,
              let desc = doorProp["description"]?.stringValue else {
            Issue.record("moot_memory_search door property must have a description field")
            return
        }
        #expect(desc.contains("guess"),
                "door description must mention 'guess' (the A1 front-door name); got: \(desc)")
    }
}
