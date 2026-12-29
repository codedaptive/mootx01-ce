// ContractDaemonHarness+withDaemon.swift
//
// Full lifecycle convenience: temp dir, spawn, authenticate, run the body, stop.

import Foundation
import AriaMCP
import MootDaemonProvider

// MARK: - Convenience: make + start + auth + teardown

extension ContractDaemonHarness {

    /// Full lifecycle: create temp dir, spawn daemon, authenticate, run `body`, stop.
    ///
    /// The temp directory and its contents are removed after `body` returns or throws.
    static func withDaemon(
        binary: URL,
        additionalEnv: [String: String] = [:],
        _ body: (ContractDaemonHarness, inout AuthenticatedSession) throws -> Void
    ) throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-contract-\(UUID())", isDirectory: true)
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }

        let harness = ContractDaemonHarness(
            daemonBinary: binary, estateDir: tmp, additionalEnv: additionalEnv
        )
        try harness.start()
        defer { harness.stop() }
        var session = try harness.authenticate()
        try body(harness, &session)
    }
}
