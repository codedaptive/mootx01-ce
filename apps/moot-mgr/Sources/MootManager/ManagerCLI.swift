// ManagerCLI.swift
//
// The CLI surface for moot-mgr: argument parsing into a typed command,
// and the driver that runs a command against a MootManager. Kept in the library
// (not the executable target) so the tests can exercise the full parse→dispatch
// path without spawning a process.
//
// Command surface:
//   moot-mgr monitoring on        — set the global switch ON (broadcast)
//   moot-mgr monitoring off       — set the global switch OFF (broadcast)
//   moot-mgr monitoring status    — print "ON"/"OFF"
//   moot-mgr retention run        — run one retention pass now
//   moot-mgr status               — print the full read/status surface
//   moot-mgr serve                — run the resident host (blocks)
//   moot-mgr help                 — usage

import Foundation

// MARK: - CLI parsing

public enum ManagerCLI {

    /// Parse `arguments` (excluding the program name) into a `ManagerCommand`.
    ///
    /// - Parameter arguments: The argument list without `argv[0]`.
    /// - Returns: The parsed command, or `nil` if the arguments are not a
    ///   recognised command (the caller prints usage and exits non-zero).
    public static func parse(_ arguments: [String]) -> ManagerCommand? {
        guard let first = arguments.first else {
            // No subcommand → show help (a bare invocation is informational,
            // not an error).
            return .help
        }
        switch first {
        case "help", "--help", "-h":
            return .help
        case "status":
            return .status
        case "serve":
            return .serve
        case "monitoring":
            // Second token selects the monitoring action.
            guard arguments.count >= 2 else { return nil }
            switch arguments[1] {
            case "on": return .monitoringOn
            case "off": return .monitoringOff
            case "status": return .monitoringStatus
            default: return nil
            }
        case "retention":
            guard arguments.count >= 2, arguments[1] == "run" else { return nil }
            return .retentionRun
        default:
            return nil
        }
    }

    /// Usage text for the `help` command and parse failures.
    public static let usage = """
    moot-mgr — MOOTx01 observer/manager

    USAGE:
      moot-mgr <command>

    COMMANDS:
      monitoring on        Enable monitoring fleet-wide (broadcast to consumers)
      monitoring off       Disable monitoring fleet-wide
      monitoring status    Print the current monitoring state (ON/OFF)
      retention run        Run one retention pass now (roll off old samples)
      status               Print the full status surface
      serve                Run the resident host: loopback HTTP read-API +
                           gated UDS control channel + retention loop (blocks)
      help                 Print this message

    ENVIRONMENT:
      MOOT_MGR_RETENTION_SECONDS          Retention window in seconds (default 604800 = 7d)
      MOOT_MGR_RETENTION_CADENCE_SECONDS  Resident retention-loop cadence (default 3600 = 1h)
      MOOT_MGR_HTTP_PORT                  Loopback HTTP read-API port (serve; default 4200)
      MOOT_MGR_CONTROL_TOKEN             Bearer token gating HTTP control (serve; required, >=16 chars)
      MOOT_MGR_CONTROL_SOCKET            UDS path for the gated control channel (serve)
      MOOT_MGR_ESTATES_DIR               Directory for SQLite-backed admin estates (serve; default: `estates` beside the stats store)
    """
}
