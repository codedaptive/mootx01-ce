// MemoryToolAdapterDefectsTests+Support.swift
//
// The harness and the assertions several pieces of MemoryToolAdapterDefectsTests share:
// the in-memory estate with the memory tool enabled, one-command dispatch, and the
// reply, drawer and JSON-RPC error checks.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryToolAdapterDefectsTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    static let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    func makeHarness(
        environment: [String: String] = ["MOOTX01_MEMORY_TOOL": "1"]
    ) async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        // The memory tool is opt-in. The flag is injected through the dispatcher
        // so no test races the process-wide environment.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "memory-tool-defects-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.fixtureCaptureInstant)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle, environment: environment))
    }

    /// The text of the first content block of a tools/call result.
    func text(of result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?
            .first?.objectValue?["text"]?.stringValue ?? ""
    }

    /// Dispatch one `memory` command and return the raw tools/call result.
    func memory(
        _ dispatcher: ToolDispatcher, _ arguments: [String: JSONValue]
    ) async throws -> JSONValue {
        try await dispatcher.dispatch(name: "memory", arguments: .object(arguments))
    }

    /// Create `path` with `body` through the create command, and check the success reply.
    func createFile(_ dispatcher: ToolDispatcher, path: String, body: String) async throws {
        let reply = try await memory(dispatcher, [
            "command": .string("create"),
            "path": .string(path),
            "file_text": .string(body),
        ])
        #expect(reply.objectValue?["isError"] == .bool(false), "a successful create is a text result")
        #expect(text(of: reply) == "File created successfully at: \(path)", "got: \(text(of: reply))")
    }

    /// The full reply of a `view` call on `path`, with an optional view_range.
    func view(
        _ dispatcher: ToolDispatcher, path: String, viewRange: JSONValue? = nil
    ) async throws -> JSONValue {
        var arguments: [String: JSONValue] = ["command": .string("view"), "path": .string(path)]
        if let viewRange { arguments["view_range"] = viewRange }
        return try await memory(dispatcher, arguments)
    }

    /// A str_replace of "a" by `newStr` on `path`.
    func replaceA(
        _ dispatcher: ToolDispatcher, path: String, with newStr: String
    ) async throws -> JSONValue {
        try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string(path),
            "old_str": .string("a"),
            "new_str": .string(newStr),
        ])
    }

    /// The row ids of every drawer in the estate, active or not.
    func drawerIDs(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Set<String> {
        let drawers = try await kit.allDrawers(in: handle, hydrationLevel: .structured, limit: nil)
        return Set(drawers.map(\.id))
    }

    /// Assert that `reply` is a refusal: an isError true text result whose text is `expected`.
    func expectRefusal(
        _ reply: JSONValue, _ expected: String, sourceLocation: SourceLocation = #_sourceLocation
    ) {
        let isError = reply.objectValue?["isError"]
        #expect(isError == .bool(true),
                "a refusal is an isError true result; got isError \(String(describing: isError))",
                sourceLocation: sourceLocation)
        #expect(text(of: reply) == expected, "got: \(text(of: reply))", sourceLocation: sourceLocation)
    }

    /// True when two strings hold the same UTF-8 bytes. Swift `==` applies canonical
    /// equivalence, which would hide the CRLF and combining-mark cases of the scalar text rules.
    func sameBytes(_ a: String, _ b: String) -> Bool {
        Array(a.utf8) == Array(b.utf8)
    }

    /// A live drawer of the adapter's wing, read through the kit.
    struct LiveMemory: Sendable {
        let id: String
        let content: String
        let embeddingModelID: String
    }

    /// The live drawers the adapter's wing holds for `path`: wing `memories`, room the path
    /// relative to /memories. Read through the kit rather than the tool, so a defect in the
    /// tool's own read cannot hide a defect in what it filed.
    func liveMemories(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, path: String
    ) async throws -> [LiveMemory] {
        let room = String(path.dropFirst("/memories/".count))
        let drawers = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        let names = try await kit.resolveNodeNames(handle, parentNodeIds: drawers.map(\.parentNodeId))
        return drawers
            .filter { drawer in
                drawer.tombstonedAt == nil && !drawer.isKnewPast && !drawer.isTerminal
                    && names[drawer.parentNodeId]?.wing == "memories"
                    && names[drawer.parentNodeId]?.room == room
            }
            .map { LiveMemory(id: $0.id, content: $0.content, embeddingModelID: $0.embeddingModelID) }
    }

    /// Assert that the live drawers for `path` hold exactly `expected`, in order, compared byte for byte.
    func expectLiveContents(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, path: String, _ expected: [String],
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        let live = try await liveMemories(kit, handle, path: path).map(\.content)
        let same = live.count == expected.count && zip(live, expected).allSatisfy { pair in sameBytes(pair.0, pair.1) }
        let want = expected.map { $0.debugDescription }.joined(separator: ", ")
        let got = live.map { $0.debugDescription }.joined(separator: ", ")
        #expect(same, "the live drawers for \(path) must hold [\(want)]; got [\(got)]",
                sourceLocation: sourceLocation)
    }

    /// Assert that no drawer was filed or withdrawn since `before`: the set of every drawer id,
    /// active or not, is the same as it was.
    func expectDrawerSetUnchanged(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, before: Set<String>,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        let after = try await drawerIDs(kit, handle)
        #expect(after == before, "a refused call must file and withdraw nothing; the drawer set changed",
                sourceLocation: sourceLocation)
    }

    /// The outcome of one tools/call on the dispatcher: the reply, or the JSON-RPC error the call threw.
    enum CallOutcome: Sendable {
        case reply(JSONValue)
        case refused(JSONRPCError)
    }

    /// Dispatch one `memory` command and report what came back: the reply, or the JSON-RPC
    /// error the call threw. On this path a -32602 refusal is a thrown JSONRPCError, so it is caught here.
    func callOutcome(
        _ dispatcher: ToolDispatcher, _ arguments: [String: JSONValue]
    ) async throws -> CallOutcome {
        do {
            return .reply(try await memory(dispatcher, arguments))
        } catch let error as JSONRPCError {
            return .refused(error)
        }
    }

    /// The -32602 object the shared decoder shape gives: `data` carries
    /// `code`, `path` (`$.<key>`), `message`, and `correction` where the rule has one. Written
    /// out from the contract's texts, never built from the runner's own error types.
    static func invalidArgument(_ message: String, key: String, correction: String? = nil) -> JSONRPCError {
        var data: [String: JSONValue] = [
            "code": .string("invalid_argument"),
            "path": .string("$.\(key)"),
            "message": .string(message),
        ]
        if let correction { data["correction"] = .string(correction) }
        return JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: message, data: .object(data))
    }

    /// Assert that a call was refused with exactly `expected`: the whole JSON-RPC error object,
    /// code, message and data. A reply is a failure.
    func expectJSONRPCError(
        _ outcome: CallOutcome, _ expected: JSONRPCError, sourceLocation: SourceLocation = #_sourceLocation
    ) {
        switch outcome {
        case .refused(let error):
            #expect(error == expected, "got \(error); want \(expected)", sourceLocation: sourceLocation)
        case .reply(let reply):
            Issue.record("the call must be refused with \(expected.code) and \"\(expected.message)\"; got reply: \(text(of: reply))",
                         sourceLocation: sourceLocation)
        }
    }
}
