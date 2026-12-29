import Foundation

public struct JSONRPCResponse: Sendable, Equatable {
    public let jsonrpc: String
    public let id: JSONValue
    public let payload: Payload

    public enum Payload: Sendable, Equatable {
        case result(JSONValue)
        case error(JSONRPCError)
    }

    public init(id: JSONValue, payload: Payload) {
        self.jsonrpc = "2.0"
        self.id = id
        self.payload = payload
    }

    public static func ok(_ id: JSONValue, _ result: JSONValue) -> JSONRPCResponse {
        JSONRPCResponse(id: id, payload: .result(result))
    }

    public static func failure(_ id: JSONValue, _ error: JSONRPCError) -> JSONRPCResponse {
        JSONRPCResponse(id: id, payload: .error(error))
    }
}
