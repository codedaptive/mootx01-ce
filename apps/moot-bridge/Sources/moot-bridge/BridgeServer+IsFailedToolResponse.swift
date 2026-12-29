import Foundation

extension BridgeServer {
    /// True when a backend's response line is a JSON-RPC `error` or a tool
    /// result flagged `isError: true`. Exposed as `static` for unit testing.
    static func isFailedToolResponse(_ response: Data) -> Bool {
        guard let parsed = try? JSONDecoder().decode(JSONValue.self, from: response) else {
            return true
        }
        if parsed["error"] != nil { return true }
        if case .bool(true)? = parsed["result"]?["isError"] { return true }
        return false
    }
}
