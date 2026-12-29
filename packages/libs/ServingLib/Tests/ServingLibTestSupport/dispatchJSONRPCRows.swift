import ServingLib

package let dispatchJSONRPCRows: [DispatchJSONRPCRow] = [
    DispatchJSONRPCRow(
        name: "parse error",
        body: "this is not json",
        expected: .failurePrefix(code: -32700, prefix: "Parse error: "),
        handled: 0
    ),
    DispatchJSONRPCRow(
        name: "invalid envelope",
        body: #"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
        expected: .exact(.failure(.null, JSONRPCError(code: -32600, message: "Invalid Request: malformed JSON-RPC envelope"))),
        handled: 0
    ),
    DispatchJSONRPCRow(
        name: "valid request",
        body: #"{"jsonrpc":"2.0","id":9,"method":"tools/list"}"#,
        expected: .exact(.ok(.integer(9), .object(["method": .string("tools/list")]))),
        handled: 1
    ),
    DispatchJSONRPCRow(
        name: "notification",
        body: #"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        expected: .exact(nil),
        handled: 1
    ),
]
