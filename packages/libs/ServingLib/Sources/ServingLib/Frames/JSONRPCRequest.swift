import Foundation

public struct JSONRPCRequest: Sendable, Equatable {
    public let jsonrpc: String
    public let id: JSONValue?
    public let method: String
    public let params: JSONValue?

    public init(
        jsonrpc: String = "2.0",
        id: JSONValue?,
        method: String,
        params: JSONValue?
    ) {
        self.jsonrpc = jsonrpc
        self.id = id
        self.method = method
        self.params = params
    }

    public var isNotification: Bool { id == nil }

    public static func decode(_ value: JSONValue) -> JSONRPCRequest? {
        guard let object = value.objectValue else { return nil }
        guard let jsonrpc = object["jsonrpc"]?.stringValue, jsonrpc == "2.0" else {
            return nil
        }
        guard let method = object["method"]?.stringValue else { return nil }
        let id = object["id"]
        let params = object["params"]
        return JSONRPCRequest(jsonrpc: jsonrpc, id: id, method: method, params: params)
    }
}
