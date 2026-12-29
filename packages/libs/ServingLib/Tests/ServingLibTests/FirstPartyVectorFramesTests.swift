import Foundation
import Testing
import ServingLib
import ServingLibTestSupport

@Suite("First-party vector frames")
struct FirstPartyVectorFramesTests {

    private static let vectorURL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .appendingPathComponent("../Conformance/first_party_provider_v1_vectors.json")
        .standardizedFileURL

    @Test func jsonrpcExamplesDecodeAndReachTheCaller() async throws {
        let root = try #require(try JSONValue.parse(Data(contentsOf: Self.vectorURL)).objectValue)
        let examples = try #require(root["jsonrpc_examples"]?.arrayValue)
        var requests: [JSONRPCRequest] = []
        for (index, example) in examples.enumerated() {
            let frame = try JSONValue.parse(example.encoded())
            requests.append(try #require(JSONRPCRequest.decode(frame), "example \(index) does not decode"))
        }
        #expect(requests.map(\.method) == ["tools/list", "tools/call", "tools/call"])
        #expect(requests.map(\.id) == [.integer(1), .integer(2), .integer(3)])

        let caller = RecordingCaller()
        let toolCalls = requests.filter { $0.method == "tools/call" }
        for request in toolCalls {
            _ = try await mcpToolsCallResult(params: request.params, caller: caller)
        }
        let calls = await caller.calls
        #expect(calls.map(\.name) == ["moot_file_memory", "moot_memory_get"])
        #expect(calls.map(\.arguments) == [
            .object([
                "content": .string("The lake path is on the north side."),
                "subject": .string("Lake path"),
                "location": .string("field notes"),
            ]),
            .object(["memory_id": .string("11111111-2222-3333-4444-555555555555")]),
        ])
    }
}
