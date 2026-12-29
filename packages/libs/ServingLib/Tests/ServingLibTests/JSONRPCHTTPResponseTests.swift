import Foundation
import Synchronization
import Testing
import ServingLib

private final class RecordingLogger: ServingLogger {
    private let messages = Mutex<[String]>([])

    func log(_ message: String) { messages.withLock { $0.append(message) } }

    var recorded: [String] { messages.withLock { $0 } }
}

@Suite("JSON-RPC HTTP response")
struct JSONRPCHTTPResponseTests {

    @Test(arguments: [
        ("result", JSONRPCResponse.ok(.integer(7), .object(["ok": .bool(true)])),
         #"{"jsonrpc":"2.0","id":7,"result":{"ok":true}}"#),
        ("string id", JSONRPCResponse.ok(.string("req-1"), .array([.integer(1), .string("two")])),
         #"{"jsonrpc":"2.0","id":"req-1","result":[1,"two"]}"#),
        ("error with data", JSONRPCResponse.failure(.integer(3), JSONRPCError(code: -32010, message: "tool failed", data: .string("why"))),
         #"{"jsonrpc":"2.0","id":3,"error":{"code":-32010,"message":"tool failed","data":"why"}}"#),
    ])
    func jsonRPCHTTPResponseEncodesA200JSONBody(name: String, response: JSONRPCResponse, expected: String) throws {
        let logger = RecordingLogger()
        let http = jsonRPCHTTPResponse(response, logger: logger)
        #expect(http.status == 200, "\(name)")
        #expect(http.headers == ["Content-Type": "application/json"], "\(name)")
        #expect(String(decoding: http.body, as: UTF8.self) == expected, "\(name)")
        #expect(logger.recorded == [], "\(name)")
    }

    @Test(arguments: [
        ("null id", JSONValue.null, -32700, "Parse error: x",
         #"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error: x"}}"#),
        ("integer id", JSONValue.integer(4), -32601, "Method not found: nope",
         #"{"jsonrpc":"2.0","id":4,"error":{"code":-32601,"message":"Method not found: nope"}}"#),
    ])
    func jsonRPCErrorHTTPResponseCarriesTheErrorIn200(name: String, id: JSONValue, code: Int, message: String, expected: String) throws {
        let http = jsonRPCErrorHTTPResponse(id, code: code, message: message)
        #expect(http.status == 200, "\(name)")
        #expect(http.headers == ["Content-Type": "application/json"], "\(name)")
        #expect(String(decoding: http.body, as: UTF8.self) == expected, "\(name)")
    }
}
