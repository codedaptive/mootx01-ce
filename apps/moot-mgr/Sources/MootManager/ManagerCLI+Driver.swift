// ManagerCLI+Driver.swift
//
// The CLI driver: runs a parsed one-shot command against a started MootManager.

import Foundation

// MARK: - CLI driver

extension ManagerCLI {

    /// Run a parsed command against a started manager and return the text to
    /// print to stdout. The caller owns process start/stop and the clock.
    ///
    /// `help` returns the usage text and needs no manager; this driver covers
    /// the commands that touch the store.
    ///
    /// - Parameters:
    ///   - command: The parsed command.
    ///   - manager: A manager on which `start()` has already been called.
    ///   - now:     The current time, injected for determinism in tests.
    /// - Returns: The stdout text for the command.
    /// - Throws: Any error from the underlying manager operation.
    public static func run(
        _ command: ManagerCommand,
        manager: MootManager,
        now: Date
    ) async throws -> String {
        switch command {
        case .help:
            return usage
        case .monitoringOn:
            try await manager.setMonitoring(true)
            return "monitoring: ON"
        case .monitoringOff:
            try await manager.setMonitoring(false)
            return "monitoring: OFF"
        case .monitoringStatus:
            let on = try await manager.isMonitoring()
            return "monitoring: \(on ? "ON" : "OFF")"
        case .retentionRun:
            let deleted = try await manager.runRetention(now: now)
            return "retention: rolled off \(deleted) rows"
        case .status:
            let report = try await manager.status(now: now)
            return report.renderText()
        case .serve:
            // `serve` is a long-running surface handled by the executable's
            // `main` (it owns the host lifecycle and blocks). It is not a
            // one-shot store operation, so this driver does not run it.
            return "serve: handled by the resident host entry point"
        }
    }
}
