import Foundation

public func dispatchJSONRPC(_ body: Data, handler: any JSONRPCHandler) async -> JSONRPCResponse? {
    let parsed: JSONValue
    do {
        parsed = try JSONValue.parse(body)
    } catch {
        return .failure(.null, JSONRPCError(code: JSONRPCErrorCode.parseError, message: "Parse error: \(error)"))
    }
    guard let rpc = JSONRPCRequest.decode(parsed) else {
        return .failure(
            .null,
            JSONRPCError(code: JSONRPCErrorCode.invalidRequest, message: "Invalid Request: malformed JSON-RPC envelope")
        )
    }
    return await handler.handle(rpc)
}
