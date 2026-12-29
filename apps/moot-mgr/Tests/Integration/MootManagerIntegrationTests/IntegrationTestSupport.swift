// IntegrationTestSupport.swift
//
// The shared temp-path and loopback-request helpers for this folder. Each suite
// passes its own short tag, so the paths it makes keep that suite's prefix.

import Foundation

/// A fresh temp store URL: `<tmp>/<tag>-<UUID>/stats.sqlite`.
func integrationTempStoreURL(tag: String) -> URL {
    FileManager.default.temporaryDirectory
        .appendingPathComponent("\(tag)-\(UUID().uuidString)", isDirectory: true)
        .appendingPathComponent("stats.sqlite", isDirectory: false)
}

/// A fresh temp estates directory: `<tmp>/<tag>-<UUID>`.
func integrationTempEstatesDir(tag: String) -> URL {
    FileManager.default.temporaryDirectory
        .appendingPathComponent("\(tag)-\(UUID().uuidString)", isDirectory: true)
}

/// A fresh control socket path: `/tmp/<tag>-<8 hex>.sock`. UDS paths are limited
/// to ~104 characters, so tags stay short.
func integrationTempSocketPath(tag: String) -> String {
    "/tmp/\(tag)-\(UUID().uuidString.prefix(8)).sock"
}

/// One HTTP request over loopback → (status, body).
func integrationLoopbackRequest(
    port: UInt16, method: String, path: String,
    headers: [String: String] = [:], body: Data? = nil
) async throws -> (status: Int, body: String) {
    // Raw-socket client — URLSession.shared times out against 127.0.0.1 on the
    // macos-26 CI runner (see LoopbackHTTPTestClient).
    let r = try await loopbackHTTP(port: port, method: method, path: path, headers: headers, body: body)
    return (r.status, r.body)
}
