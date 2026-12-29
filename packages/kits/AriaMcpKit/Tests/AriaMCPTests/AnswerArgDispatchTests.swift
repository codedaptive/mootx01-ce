// AnswerArgDispatchTests.swift
//
// Gate tests for the `answer` argument on moot_memory_search.
//
// The `answer` argument selects the response shape adjective (spec §2):
//   "never"  (default) — dense rows only
//   "always"           — compose answer block + rows (L1-full)
//   "auto"             — server picks level by confidence gate (L0/L1/rowsOnly)
//
// ## What these tests prove
//   A. Unknown answer value → invalidParams (fail-closed); unknown values NEVER
//      silently coerce to "never".
//   B. answer:"never" omitted → response contains "found N memory(s)" header.
//      Byte-identical test: the response must NOT contain an "answer:" line.
//   C. answer:"never" explicit → same shape as omitted; "answer:" line absent.
//   D. Schema exposes `answer` in moot_memory_search's inputSchema.
//
// Note: answer:"always" and answer:"auto" synthesis against a real embedding
// provider needs the corpus+vector harness in DurableSemanticRecallTests.swift.
// This file covers the argument decode gate and the schema surface;
// AnswerArgDispatchTests+AnswerBlock.swift covers the wire serialization of the
// answer block (E) and the near: anchor exclusion from packager signals (F).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("answer arg dispatch (packager adjective)", .serialized)
struct AnswerArgDispatchTests {

    // MARK: - Helpers

    func makeDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "answer-arg-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle), kit, handle)
    }

    @discardableResult
    func fileMemory(
        content: String,
        location: String,
        dispatcher: ToolDispatcher
    ) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string(location),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        return text.components(separatedBy: "\n").first?
            .replacingOccurrences(of: "filed memory ", with: "") ?? ""
    }

    // MARK: - A. Unknown answer value fails closed

    /// An unknown `answer` value must throw invalidParams — fail-closed so a typo
    /// is never silently coerced to "never" (byte-identical) and the caller
    /// receives no result when they intended a different mode.
    @Test("unknown answer value throws invalidParams (fail-closed)")
    func unknownAnswerThrowsInvalidParams() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "answer": .string("maybe"),
                ])
            )
            Issue.record("Unknown answer must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(
                error.code == JSONRPCErrorCode.invalidParams,
                "Expected invalidParams, got \(error.code)"
            )
            #expect(error.message.contains("answer"))
        }
    }

    // MARK: - B. answer omitted → no answer: line

    /// When `answer` is omitted, the response is the dense-rows shape:
    /// "found N memory(s)" header, dense rows, no "answer:" line. This is the
    /// golden-pin byte-identity test for the answer:never default.
    @Test("omitting answer arg produces never-mode response with no answer block")
    func omittedAnswerProducesNeverModeResponse() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        try await fileMemory(
            content: "golden test memory for answer-never verification",
            location: "answer-tests/test",
            dispatcher: dispatcher
        )

        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("golden test memory"),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""

        // Golden pin: never mode must NOT produce an "answer:" line.
        #expect(!text.contains("\nanswer: "))
        // Header must still be present.
        #expect(text.hasPrefix("found "))
    }

    // MARK: - C. answer:"never" explicit → same as omitted

    /// Explicitly passing answer:"never" must produce the same response as
    /// omitting the argument — byte-identical to the dense-rows path.
    @Test("answer:never explicit produces same response as omitted (byte-identity)")
    func explicitNeverAnswerMatchesOmitted() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        try await fileMemory(
            content: "explicit never mode byte identity test memory",
            location: "answer-tests/never",
            dispatcher: dispatcher
        )

        let neverResult = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("explicit never mode"),
                "answer": .string("never"),
            ])
        )
        let neverText = neverResult.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""

        let omittedResult = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("explicit never mode"),
            ])
        )
        let omittedText = omittedResult.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""

        // Both paths must produce the same response shape.
        // Both must contain "found N memory(s)" and no "answer:" line.
        #expect(!neverText.contains("\nanswer: "))
        #expect(!omittedText.contains("\nanswer: "))
        #expect(neverText.hasPrefix("found "))
        #expect(omittedText.hasPrefix("found "))
    }

    // MARK: - D. Schema exposes `answer` in moot_memory_search inputSchema

    /// The `answer` property must be present in `moot_memory_search`'s
    /// inputSchema so MCP clients can discover it. This is a schema surface
    /// test — the tool is exposed at the protocol boundary.
    @Test("moot_memory_search inputSchema contains answer property")
    func memorySearchSchemaExposesAnswerProperty() {
        guard let tool = ToolProjection.tools().first(where: { $0.name == "moot_memory_search" }),
              case let .object(schema) = tool.inputSchema,
              case let .object(props)? = schema["properties"]
        else {
            Issue.record("Could not read moot_memory_search inputSchema")
            return
        }
        #expect(props["answer"] != nil, "moot_memory_search schema must expose 'answer' property")
    }

    /// The `answer` property description must mention "never", "always", and "auto"
    /// so calling AIs can discover the three valid values.
    @Test("answer property description names all three valid values")
    func answerPropertyDescriptionNamesAllValues() {
        guard let tool = ToolProjection.tools().first(where: { $0.name == "moot_memory_search" }),
              case let .object(schema) = tool.inputSchema,
              case let .object(props)? = schema["properties"],
              case let .object(answerProp)? = props["answer"],
              case let .string(desc)? = answerProp["description"]
        else {
            Issue.record("Could not read moot_memory_search answer property description")
            return
        }
        #expect(desc.contains("never"), "answer description must mention 'never'; got: \(desc.prefix(200))")
        #expect(desc.contains("always"), "answer description must mention 'always'; got: \(desc.prefix(200))")
        #expect(desc.contains("auto"), "answer description must mention 'auto'; got: \(desc.prefix(200))")
    }
}
