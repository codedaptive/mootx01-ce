// HarnessError.swift
//
// The errors ContractDaemonHarness throws while starting, authenticating and calling the daemon.

import Foundation

// MARK: - Errors

enum HarnessError: Error, CustomStringConvertible {
    case daemonBinaryNotFound
    case daemonFailedToStart(String)
    case descriptorNotFound(waited: TimeInterval)
    case authFailed(String)
    case callFailed(Int, String)
    case badResponseMAC
    case invalidResponseJSON
    case jsonRPCError(code: Int, message: String)

    var description: String {
        switch self {
        case .daemonBinaryNotFound:
            return "mootx01-daemon-contract-host binary not found — run the contract tests through make test-one, which builds it"
        case .daemonFailedToStart(let msg):
            return "daemon failed to start: \(msg)"
        case .descriptorNotFound(let waited):
            return "descriptor file not found after \(Int(waited))s"
        case .authFailed(let msg):
            return "auth ceremony failed: \(msg)"
        case .callFailed(let status, let body):
            return "HTTP \(status): \(body)"
        case .badResponseMAC:
            return "response MAC verification failed"
        case .invalidResponseJSON:
            return "response JSON could not be parsed"
        case .jsonRPCError(let code, let msg):
            return "JSON-RPC error \(code): \(msg)"
        }
    }
}
