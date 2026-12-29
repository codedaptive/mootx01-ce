import Foundation

extension MCPStdioClient {

    // MARK: - JSON-RPC core

    /// Send one JSON-RPC request and return its `result` value (as a
    /// Foundation JSON object). Throws on a JSON-RPC `error` or transport
    /// failure.
    func sendRequest(method: String, params: [String: Any]) async throws -> Any {
        let id = nextRequestID
        nextRequestID += 1
        let envelope: [String: Any] = [
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        ]
        let requestData = try JSONSerialization.data(withJSONObject: envelope)
        let responseData = try await sendLine(requestData)

        guard let response = try JSONSerialization.jsonObject(with: responseData) as? [String: Any] else {
            throw MCPClientError("malformed JSON-RPC response (not an object)")
        }
        if let error = response["error"] as? [String: Any] {
            let message = (error["message"] as? String) ?? "unknown JSON-RPC error"
            throw MCPClientError("JSON-RPC error: \(message)")
        }
        guard let result = response["result"] else {
            throw MCPClientError("JSON-RPC response had no result")
        }
        return result
    }
}
