import Foundation

public func proxyIsJSONRPCResponse(_ body: Data) -> Bool {
    guard case .object(let members)? = try? JSONValue.parse(body),
          members["jsonrpc"] == .string("2.0"),
          members["id"] != nil else { return false }
    return (members["result"] != nil) != (members["error"] != nil)
}
