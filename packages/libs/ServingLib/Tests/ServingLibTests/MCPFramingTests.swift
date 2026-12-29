import Foundation
import Testing
import ServingLib
import ServingLibTestSupport

private struct Fields: MCPInitializeFieldSupplier {
    var serverInfo: [String: JSONValue] = [:]
    var capabilities: [String: JSONValue] = [:]
    func serverInfoFields() -> [String: JSONValue] { serverInfo }
    func capabilityFields() -> [String: JSONValue] { capabilities }
}

private struct Tools: MCPToolListSource {
    let descriptors: [MCPToolDescriptor]
    func toolDescriptors() async -> [MCPToolDescriptor] { descriptors }
}

private let standardCapabilities: [String: JSONValue] = [
    "tools": .object([:]),
    "resources": .object(["subscribe": .bool(false), "listChanged": .bool(false)]),
    "prompts": .object(["listChanged": .bool(false)]),
    "logging": .object([:]),
]

@Suite("MCP framing")
struct MCPFramingTests {

    @Test(arguments: [
        ("2025-11-25" as String?, "2025-11-25"),
        ("2025-03-26", "2025-03-26"),
        ("2024-11-05", "2024-11-05"),
        ("2099-01-01", "2025-11-25"),
        ("not-a-version-at-all", "2025-11-25"),
        (nil, "2025-11-25"),
    ])
    func negotiateEchoesSupportedVersionsElseLatest(requested: String?, expected: String) {
        #expect(MCPProtocolVersions.negotiate(requested: requested) == expected)
    }

    @Test func supportedProtocolVersionsAreLatestFirst() {
        #expect(MCPProtocolVersions.supportedProtocolVersions == ["2025-11-25", "2025-03-26", "2024-11-05"])
        #expect(MCPProtocolVersions.latestSupportedProtocolVersion == "2025-11-25")
    }

    @Test func mcpInitializeResultWithoutSupplierFields() {
        let result = mcpInitializeResult(
            params: .object(["protocolVersion": .string("2024-11-05")]),
            serverName: "Server", serverVersion: "1.2.3", fields: Fields()
        )
        #expect(result == .object([
            "protocolVersion": .string("2024-11-05"),
            "capabilities": .object(standardCapabilities),
            "serverInfo": .object(["name": .string("Server"), "version": .string("1.2.3")]),
        ]))
    }

    @Test func mcpInitializeResultSupplierFieldsAddAndWin() {
        let fields = Fields(
            serverInfo: ["name": .string("Host"), "instanceIdentifier": .string("abc")],
            capabilities: ["authenticated": .object([:]), "tools": .object(["listChanged": .bool(true)])]
        )
        let result = mcpInitializeResult(params: nil, serverName: "Server", serverVersion: "1.2.3", fields: fields)
        var capabilities = standardCapabilities
        capabilities["authenticated"] = .object([:])
        capabilities["tools"] = .object(["listChanged": .bool(true)])
        #expect(result == .object([
            "protocolVersion": .string("2025-11-25"),
            "capabilities": .object(capabilities),
            "serverInfo": .object([
                "name": .string("Host"), "version": .string("1.2.3"), "instanceIdentifier": .string("abc"),
            ]),
        ]))
    }

    @Test func mcpToolsListResultAddsOptionalKeysOnlyWhenPresent() async {
        let source = Tools(descriptors: [
            MCPToolDescriptor(name: "plain", description: "text only", inputSchema: .object(["type": .string("object")])),
            MCPToolDescriptor(
                name: "rich", description: "structured", inputSchema: .object([:]),
                outputSchema: .object(["type": .string("object")]), annotations: .object(["readOnlyHint": .bool(true)])
            ),
        ])
        #expect(await mcpToolsListResult(source: source) == .object(["tools": .array([
            .object([
                "name": .string("plain"), "description": .string("text only"),
                "inputSchema": .object(["type": .string("object")]),
            ]),
            .object([
                "name": .string("rich"), "description": .string("structured"), "inputSchema": .object([:]),
                "outputSchema": .object(["type": .string("object")]), "annotations": .object(["readOnlyHint": .bool(true)]),
            ]),
        ])]))
    }

    @Test(arguments: [
        ("absent params", nil as JSONValue?),
        ("params not an object", .array([])),
        ("no name", .object(["arguments": .object([:])])),
        ("name not a string", .object(["name": .integer(1)])),
    ])
    func mcpToolsCallResultRequiresAName(name: String, params: JSONValue?) async {
        let caller = RecordingCaller()
        await #expect(throws: JSONRPCError(code: -32602, message: "tools/call requires a 'name' parameter")) {
            try await mcpToolsCallResult(params: params, caller: caller)
        }
        #expect(await caller.calls.isEmpty, "\(name)")
    }

    @Test func mcpToolsCallResultDefaultsArgumentsToAnEmptyObject() async throws {
        let caller = RecordingCaller()
        let result = try await mcpToolsCallResult(params: .object(["name": .string("t")]), caller: caller)
        #expect(result == .object(["called": .string("t")]))
        let call = try #require(await caller.calls.first)
        #expect(call.name == "t")
        #expect(call.arguments == .object([:]))
        #expect(call.params == ["name": .string("t")])
    }

    @Test func mcpToolsCallResultPassesTheWholeParamsObject() async throws {
        let params: [String: JSONValue] = [
            "name": .string("t"),
            "arguments": .object(["q": .string("x")]),
            "schema_version": .string("v.1.2"),
        ]
        let caller = RecordingCaller()
        _ = try await mcpToolsCallResult(params: .object(params), caller: caller)
        let call = try #require(await caller.calls.first)
        #expect(call.arguments == .object(["q": .string("x")]))
        #expect(call.params == params)
    }
}
