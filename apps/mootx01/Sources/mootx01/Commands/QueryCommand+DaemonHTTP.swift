// QueryCommand+DaemonHTTP.swift
//
// The resident HTTP path: the liveness probe and one POSTed JSON-RPC frame.

import ArgumentParser
import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import GeniusLocusKit
import MootInstallerCore
import MootEstateOpen

extension QueryCommand {
    // MARK: - Resident HTTP path

    /// TCP probe: is the daemon listening on `port`? Delegates to the
    /// shared `McpLoopback.daemonAlive` seam — one probe for query
    /// and botlink, with a 250 ms timeout.
    func daemonAlive(port: Int) -> Bool {
        McpLoopback.daemonAlive(port: port)
    }

    /// POST one JSON-RPC frame to the resident daemon and return the parsed
    /// response. Uses URLSession for a clean async/await HTTP client — no
    /// external dependencies, Foundation-only.
    ///
    /// - Parameters:
    ///   - frame: the JSON-RPC request string (single line).
    ///   - port: the daemon's loopback port.
    /// - Returns: the parsed JSON-RPC response object.
    func postToDaemon(_ frame: String, port: Int) async throws -> [String: Any] {
        guard let url = URL(string: "http://127.0.0.1:\(port)/"),
              let body = frame.data(using: .utf8) else {
            let text = "mootx01 query: cannot construct daemon request\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }

        var request = URLRequest(url: url, timeoutInterval: 120)
        request.httpMethod = "POST"
        request.httpBody = body
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("close", forHTTPHeaderField: "Connection")

        let (data, response) = try await URLSession.shared.data(for: request)
        if let http = response as? HTTPURLResponse, http.statusCode != 200 {
            let text = "mootx01 query: daemon returned HTTP \(http.statusCode)\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }

        guard let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            let text = "mootx01 query: daemon returned non-JSON response\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }
        return obj
    }
}
