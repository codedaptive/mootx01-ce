// CommunityLANCoordinator.swift
//
// LAN serving coordinator for the five lan-family endpoints (CORE-08).
//
// ARCHITECTURE
// ────────────────────────────────────────────────────────────────────────────
// This actor owns:
//   1. Serving state machine  — stopped → active → stopped (or interrupted/failed).
//   2. Eligibility engine     — reads capture-ledger.json from the layout dir;
//                               computes eligible/ineligible counts on demand.
//   3. TCP listener threads   — a dedicated Thread accepts connections on the
//                               bound socket and hands each to a Thread of its
//                               own, which serves eligible records over an
//                               authenticated HTTP lane under read and write
//                               deadlines (ioDeadlineSeconds), at most
//                               maximumConnections at once. Their blocking POSIX
//                               poll, read and write calls never occupy a
//                               cooperative-pool thread, and a client that stops
//                               sending or reading holds up only its own thread.
//   4. Nothing persisted      — the coordinator writes no state to disk and
//                               starts in .stopped on every init.
//
// FROZEN-POLICY RESTART READING
// ────────────────────────────────────────────────────────────────────────────
// The default policy, baked at build time, is OFF. Authority is the
// `hasAuthority` flag the composition passes at init. Nothing is persisted:
// neither authority nor serving state. Every init starts in .stopped, and a
// fresh lan_start is required to begin serving.
//
// This satisfies the CORE-08 criterion:
//   "Restart does not silently restore serving unless the frozen policy
//    explicitly authorizes restoration."
// The frozen policy does not authorize restoration; therefore it is never
// silently restored.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import LoopbackHTTP
import Synchronization

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - CommunityLANCoordinator

/// Implements the five LAN-family endpoints for the community 1.1 contract.
///
/// Inject one instance into `CommunityContractDispatch` after construction.
/// The coordinator uses the same `layoutURL` as `CommunityCaptureCoordinator`
/// so it can read the capture ledger for eligibility computations.
///
/// Shipped daemon: no authority, `bindAddress = "127.0.0.1"`, `lanPort = 0`
/// (OS-assigned), so `lan_start` is denied before any bind. Tests use the same
/// address and port.
public actor CommunityLANCoordinator: Sendable {

    // MARK: - Properties

    /// Layout directory — same as the capture coordinator's layoutURL.
    public let layoutURL: URL

    /// IPv4 address to bind the serving socket. "0.0.0.0" serves all interfaces
    /// when configured; the shipped daemon and tests pass "127.0.0.1".
    public let bindAddress: String

    /// TCP port to request. 0 lets the OS assign one (the shipped daemon and tests use 0).
    public let lanPort: UInt16

    /// How long (in seconds) a minted token is valid. Defaults to 86400 (24 h).
    /// Override in tests to exercise expiry without sleeping.
    public var tokenValiditySeconds: TimeInterval = 86400

    /// Closure that returns true iff LAN authority has been granted.
    ///
    /// The init captures the `hasAuthority` flag; the shipped daemon passes false.
    ///
    /// The closure is called from actor-isolated context; it must be Sendable.
    let authorityCheck: @Sendable () -> Bool

    /// Seconds a LAN client has to send its request (from the accept) and to read its
    /// answer (from the route returning); a client past either loses its connection.
    let ioDeadlineSeconds: Int

    /// Test-only announcement before each accept attempt, made on the accept thread
    /// after its stop-flag check and before its poll(); nil in production.
    var _testAcceptingSignal: (@Sendable () -> Void)? = nil

    // MARK: - Derived paths

    var ledgerURL:  URL { layoutURL.appendingPathComponent("capture-ledger.json") }

    // MARK: - Internal state

    /// Current serving state. Every init starts it as .stopped (frozen-policy
    /// default-off); nothing is read from disk.
    var servingState: ServingState = .stopped

    /// Exit latches of accept loops whose stop() is still awaiting their exit.
    ///
    /// stop() publishes .stopped before it awaits, so during that await the state
    /// no longer shows the old loop. start() waits on every latch here before it
    /// binds: with a fixed port the old listener holds it until its thread closes
    /// it on the way out, so a bind before that exit would fail with EADDRINUSE.
    var pendingExits: [LANAcceptLoopExit] = []

    // MARK: - Policy description (fixed contract string)

    /// Human-readable policy description matching the contract fixture exactly.
    static let policyDescription =
        "Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served."

    // MARK: - Init

    /// Injects an explicit authority flag; defaults to 127.0.0.1:0.
    /// The shipped daemon (hasAuthority false) and the tests use it.
    ///
    /// Using 127.0.0.1 and port 0 keeps tests sandbox-safe (no real LAN
    /// exposure) while still exercising the full TCP stack with a real kernel
    /// socket. The OS assigns an available port and `lan_start` reports the
    /// actual endpoint in its response.
    ///
    /// `ioDeadlineSeconds` is the read and write deadline each LAN connection gets;
    /// it defaults to `CommunityLANCoordinator.ioDeadlineSeconds`, and tests pass a
    /// shorter one to see a stalled client dropped without waiting the full default.
    public init(layoutURL: URL, hasAuthority: Bool, bindAddress: String = "127.0.0.1", lanPort: UInt16 = 0,
                ioDeadlineSeconds: Int = CommunityLANCoordinator.ioDeadlineSeconds) {
        self.layoutURL = layoutURL
        self.bindAddress = bindAddress
        self.lanPort = lanPort
        self.ioDeadlineSeconds = ioDeadlineSeconds
        self.authorityCheck = { hasAuthority }
    }

    /// Recompute eligibility counts and update the live filter.
    ///
    /// The live server automatically uses the new counts on subsequent requests
    /// because each LAN request's route reads the ledger file at request time (not cached).
    /// No restart is required for eligibility changes to take effect.
    ///
    /// Refused when `policyForbidsRefresh` is set, which tests do via
    /// `enablePolicyForbidsRefresh()` to model the `lan-policy-forbidden` case. In
    /// normal operation this flag is false and refresh always succeeds.
    public var policyForbidsRefresh: Bool = false
}
