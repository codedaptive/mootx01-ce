import AriaMCPWire
import ServingLib
import Testing
@testable import AriaMCP

/// The public decoder must distinguish selected-signal requests from presets
/// before executing a provider. These assertions exercise the shipped decoder.
@Suite("P01 selected signal wire contract")
struct SignalOnlyAriaTests {
    private var selector: JSONValue {
        .object(["kind": .string("dense"), "model": .string("ri"),
                 "scope": .object(["estate": .bool(true)])])
    }

    @Test("explicit RI selector is admitted")
    func selectedSignalIsAdmitted() {
        #expect(throws: Never.self) {
            _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
                "query": .string("background job recovery"),
                "signal": selector, "mode": .string("only"),
            ]))
        }
    }

    @Test("legacy preset request remains admitted")
    func presetRemainsAdmitted() {
        #expect(throws: Never.self) {
            _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
                "query": .string("background job recovery"), "preset": .string("balanced"),
            ]))
        }
    }

    @Test("missing or invalid selected mode is a mode error")
    func explicitModeRequired() {
        assertInvalid(["query": .string("retry"), "signal": selector], path: "$.mode")
        assertInvalid(["query": .string("retry"), "signal": selector,
                       "mode": .string("assisted")], path: "$.mode")
    }

    @Test("selector and preset are mutually exclusive")
    func mixedPresetRejected() {
        assertInvalid(["query": .string("retry"), "signal": selector,
                       "mode": .string("only"), "preset": .string("balanced")], path: "$.preset")
    }

    @Test("selector cannot accompany near")
    func nearRejected() {
        assertInvalid(["query": .string("retry"), "signal": selector,
                       "mode": .string("only"), "near": .string("source-id")], path: "$.near")
    }

    @Test("scope requires exactly one selector")
    func ambiguousScopeRejected() {
        let signal: JSONValue = .object([
            "kind": .string("dense"), "model": .string("ri"),
            "scope": .object(["estate": .bool(true), "wing": .string("Engineering")]),
        ])
        assertInvalid(["query": .string("retry"), "signal": signal,
                       "mode": .string("only")], path: "$.signal.scope")
    }

    @Test("selected bounds reject invalid requests before inference")
    func selectedBoundsRejected() {
        assertInvalid(["query": .string("retry"), "mode": .string("only")], path: "$.mode")
        let base: [String: JSONValue] = ["query": .string("retry"), "signal": selector,
                                       "mode": .string("only")]
        for (key, value) in [("query", JSONValue.string("  ")),
                             ("limit", JSONValue.integer(257)),
                             ("frontier_k", JSONValue.integer(257))] {
            var arguments = base
            arguments[key] = value
            assertInvalid(arguments, path: "$.\(key)")
        }
    }

    private func assertInvalid(_ arguments: [String: JSONValue], path: String) {
        do {
            _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object(arguments))
            Issue.record("Expected invalid argument at \(path)")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
            #expect(error.data?.objectValue?["path"] == .string(path))
        } catch {
            Issue.record("Expected JSONRPCError at \(path), received \(error)")
        }
    }
    @Test("assisted room scope is decoded and signal expansion conflicts remain refused")
    func assistedScopesArePublicArguments() throws {
        let id = "00000000-0000-4000-8000-000000000001"
        _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
            "query": .string("background job recovery"), "preset": .string("topic_routed"), "room_id": .string(id)]))
        _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
            "query": .string("background job recovery"), "preset": .string("lexicon_expanded"), "wing_id": .string(id)]))
        #expect(throws: (any Error).self) {
            _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
                "query": .string("background job recovery"), "signal": selector, "mode": .string("only"),
                "expand": .string("lexicon"), "wing_id": .string(id)]))
        }
    }

}
