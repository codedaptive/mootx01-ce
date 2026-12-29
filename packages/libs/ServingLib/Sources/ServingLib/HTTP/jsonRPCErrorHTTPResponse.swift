import Foundation
import LoopbackHTTP

public func jsonRPCErrorHTTPResponse(_ id: JSONValue, code: Int, message: String) -> HTTPResponse {
    let response = JSONRPCResponse.failure(id, JSONRPCError(code: code, message: message))
    let body = (try? response.encoded())
        ?? Data(#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"internal error"}}"#.utf8)
    return .json(status: 200, body: body)
}
