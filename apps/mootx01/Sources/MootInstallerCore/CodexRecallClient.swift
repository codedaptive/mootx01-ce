// CodexRecallClient.swift
//
// Codex-native memory: the hook's recall call to the resident daemon.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ServingLib

public struct CodexRecallClient: Sendable {
    private let endpoint: URL
    private let session: URLSession

    public init(port: Int, requestTimeout: Double = 1.25, resourceTimeout: Double = 2.0) {
        endpoint = URL(string: "http://127.0.0.1:\(port)")!
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = requestTimeout
        configuration.timeoutIntervalForResource = resourceTimeout
        session = URLSession(configuration: configuration)
    }

    public func recall(query: String, limit: Int) async throws -> String? {
        let arguments: [String: Any] = [
            "query": query,
            "limit": min(max(limit, 1), 5),
            // userConfirmed adds the confirmation constraint; the substrate's
            // default frame still inserts currentlyBelieve, trustworthy, and
            // sensitivityAtMost(elevated).
            "filter": "userConfirmed",
            "ack": "recall_distilled/v2",
        ]
        var request = URLRequest(url: endpoint)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: JSONValue.from(["name": "moot_recall_distilled", "arguments": arguments] as [String: Any])
        ).encoded()
        let (data, response) = try await session.data(for: request)
        guard (response as? HTTPURLResponse)?.statusCode == 200,
              let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              json["error"] == nil,
              let result = json["result"] as? [String: Any]
        else { return nil }
        if let content = result["content"] as? [[String: Any]] {
            let text = content.compactMap { $0["text"] as? String }.joined(separator: "\n")
            return text.isEmpty ? nil : text
        }
        return result["text"] as? String
    }
}
