// ContractDaemonHarness.swift
//
// Headless daemon process harness.
//
// Spawns the mootx01-daemon-contract-host binary with env-var overrides that activate
// the headless contract test mode, polls for its descriptor file, performs
// the REAL HMAC-SHA256 challenge/establish/MAC authentication ceremony over
// HTTP, and provides a `call(_:arguments:)` method for making authenticated
// MCP tool calls.
//
// The daemon binary is located by Mootx01TestSupport's contractHostBinary(): the
// MOOT_CONTRACT_TEST_DAEMON env var, or beside the currently executing SwiftPM
// test products. The unit and validation contract test
// targets depend on that executable, so a missing binary fails conformance.
//
// ARCHITECTURE NOTES
// ──────────────────
// • Each harness instance manages ONE daemon process.  Tests that need
//   different initial daemon states create separate instances.
// • The test root (auth root) is a fixed 32-byte value.  It never touches
//   the Keychain; the daemon builds its auth server through AriaMCP's
//   DEBUG-only test-root entry (FirstPartyAuthServer(testRoot:)).
// • The auth ceremony runs over real HTTP using URLSession (no mock).  The
//   session key derived from the ceremony is stored in `AuthenticatedSession`
//   and used for request MAC computation on every subsequent call.
// • The daemon is assigned a random free TCP port (via the OS by binding to
//   :0 if MOOT_CONTRACT_TEST_HTTP_PORT is 0) to allow parallel test runs
//   without port conflicts.
//
// The class holds its configuration, state and init here; its methods live in the
// ContractDaemonHarness+<Member>.swift extension files beside this one.

import Foundation
import AriaMCP
import MootDaemonProvider
import ServingLib

// MARK: - ContractDaemonHarness

/// Manages one headless daemon subprocess for contract testing.
final class ContractDaemonHarness: @unchecked Sendable {

    // ── Configuration ────────────────────────────────────────────────────────

    /// Fixed 32-byte test auth root.  Passed to AriaMCP's DEBUG-only test-root
    /// entry (FirstPartyAuthServer(testRoot:)) in the headless daemon, and used
    /// by the test-side auth ceremony.
    static let testRoot: [UInt8] = (0..<32).map { UInt8($0 &* 7 &+ 11) }

    /// Hex encoding of testRoot for the env var.
    static let testRootHex: String = testRoot.map { String(format: "%02x", $0) }.joined()

    /// Maximum time to wait for the descriptor file to appear.
    static let descriptorPollTimeout: TimeInterval = 30.0

    /// How often to poll the descriptor file.
    static let descriptorPollInterval: TimeInterval = 0.1

    // ── State ────────────────────────────────────────────────────────────────

    let process: Process
    let estateDir: URL
    let descriptorFile: URL
    /// The actual HTTP port the daemon bound to (read from the descriptor).
    var boundPort: Int = 0
    /// The parsed descriptor, set after successful startup.
    var descriptor: FirstPartyDescriptor?

    // ── Init ──────────────────────────────────────────────────────────────────

    /// Create a harness that spawns the daemon with the given estate directory.
    ///
    /// - Parameters:
    ///   - daemonBinary: the executable to spawn.
    ///   - estateDir: temp directory for estate files and the descriptor.
    ///   - additionalEnv: extra env vars (e.g. to pre-seed specific state).
    init(daemonBinary: URL, estateDir: URL, additionalEnv: [String: String] = [:]) {
        self.estateDir = estateDir
        self.descriptorFile = estateDir.appendingPathComponent("daemon-descriptor.v2.json")

        process = Process()
        process.executableURL = daemonBinary
        process.arguments = ["resident"]

        var env = ProcessInfo.processInfo.environment
        env["MOOT_CONTRACT_TEST_ESTATE_DIR"] = estateDir.path
        env["MOOT_CONTRACT_TEST_AUTH_ROOT_HEX"] = Self.testRootHex
        // Port 0 = let the OS assign a free port.
        env["MOOT_CONTRACT_TEST_HTTP_PORT"] = "0"
        for (k, v) in additionalEnv { env[k] = v }
        process.environment = env

        // Silence daemon stdout/stderr so test output stays clean.
        process.standardOutput = FileHandle.nullDevice
        process.standardError  = FileHandle.nullDevice
    }
}
