// LiveDaemonClient.swift
//
// Harness Memory Mode: the live JSON-RPC 2.0 estate client. Overview: HarnessMemoryPaths.swift.

import Foundation
import ServingLib

/// Live implementation of `DaemonClient` that POSTs JSON-RPC 2.0 requests
/// to the resident daemon at `http://127.0.0.1:<port>`.
///
/// Call shape:
/// ```json
/// { "jsonrpc": "2.0", "id": 1, "method": "tools/call",
///   "params": { "name": "<tool>", "arguments": { ... } } }
/// ```
public struct LiveDaemonClient: DaemonClient {
    private let baseURL: URL
    private let session: URLSession

    /// - Parameter port: the daemon's HTTP port (defaults to `MootPaths.defaultResidentPort`).
    ///
    /// General-purpose initializer: 5s request / 10s resource timeouts, appropriate
    /// for ingest, restore, and enable/disable paths where long lens calls are possible.
    public init(port: Int = MootPaths.defaultResidentPort) {
        self.baseURL = URL(string: "http://127.0.0.1:\(port)")!
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 5
        config.timeoutIntervalForResource = 10
        self.session = URLSession(configuration: config)
    }

    /// Hook-path initializer: caller-specified timeouts.
    ///
    /// The in-session PreToolUse hook MUST NOT freeze Claude Code while waiting
    /// for a slow or unreachable daemon. Use `timeoutIntervalForRequest: 1,
    /// timeoutIntervalForResource: 2` for hook-capture. The general init keeps
    /// 5/10s for ingest/restore/enable paths where long lens calls are possible.
    public init(
        port: Int,
        timeoutIntervalForRequest: Double,
        timeoutIntervalForResource: Double
    ) {
        self.baseURL = URL(string: "http://127.0.0.1:\(port)")!
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = timeoutIntervalForRequest
        config.timeoutIntervalForResource = timeoutIntervalForResource
        self.session = URLSession(configuration: config)
    }

    /// Testing initializer — injects a custom URLSession (e.g. backed by a mock
    /// URLProtocol). Not for production use; production code uses the port-based inits.
    init(baseURL: URL, session: URLSession) {
        self.baseURL = baseURL
        self.session = session
    }

    public func fileMemory(
        location: String,
        content: String,
        subject: String,
        eventTime: Date,
        kind: String?
    ) async throws -> Bool {
        var arguments: [String: Any] = [
            "location": location,
            "content": content,
            "subject": subject,
            "event_time": formatISO8601(eventTime),
        ]
        if let kind { arguments["kind"] = kind }
        return try await callTool("moot_file_memory", arguments: arguments) != nil
    }

    public func getMemory(id: String) async throws -> HarnessMemoryRecord? {
        let result: Any?
        do {
            result = try await callTool("moot_memory_get", arguments: ["memory_id": id])
        } catch DaemonError.refused(let code, _) where code == "memory_not_found" {
            // The server refuses with `memory_not_found` for an unknown id and
            // for a superseded row alike; both mean "no live row with this id".
            // Every other refusal, and every transport error, propagates.
            return nil
        }
        guard let result,
              let data = dataObject(from: result),
              let memories = data["memories"] as? [[String: Any]],
              let item = memories.first,
              let record = parseMemoryRecord(item) else {
            throw DaemonError.parseError
        }
        return record
    }

    public func ping() async -> Bool {
        return (try? await callTool("moot_estate_ping", arguments: [:])) != nil
    }

    // MARK: - JSON-RPC

    @discardableResult
    func callTool(_ name: String, arguments: [String: Any]) async throws -> Any? {
        var request = URLRequest(url: baseURL)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: JSONValue.from(["name": name, "arguments": arguments] as [String: Any])
        ).encoded()

        let (responseData, httpResponse) = try await session.data(for: request)
        guard let http = httpResponse as? HTTPURLResponse, http.statusCode == 200 else {
            throw DaemonError.httpError((httpResponse as? HTTPURLResponse)?.statusCode ?? 0)
        }
        guard let json = try? JSONSerialization.jsonObject(with: responseData) as? [String: Any] else {
            throw DaemonError.parseError
        }
        if let error = json["error"] {
            let msg = (error as? [String: Any])?["message"] as? String ?? String(describing: error)
            throw DaemonError.refused(code: "rpc_error", message: msg)
        }
        let result = json["result"]
        // ARIA v2 refusal: HTTP 200, no JSON-RPC error, the tool result itself
        // says no. `structuredContent.error` carries the code; `isError` is the
        // MCP-level flag. Either one makes this a refusal, never a result.
        if let obj = result as? [String: Any] {
            let structured = obj["structuredContent"] as? [String: Any]
            let refusal = structured?["error"] as? [String: Any]
            if refusal != nil || (obj["isError"] as? Bool) == true {
                let code = refusal?["code"] as? String ?? ""
                let contentText = ((obj["content"] as? [[String: Any]])?.first?["text"] as? String)
                let message = refusal?["message"] as? String ?? contentText ?? ""
                throw DaemonError.refused(code: code, message: message)
            }
        }
        return result
    }
}
