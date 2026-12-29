// ResidentLivenessExit.swift
//
// Ends a resident process whose request gate has stopped making progress
// (S-617 item 2, S-628). AriaMcpKit's gate liveness monitor reports a gate that
// stayed full with no request completing past its bound; a process in that
// state answers nothing but 503s and never recovers by itself. Both resident
// hosts (`mootx01 serve` and `mootx01-daemon resident`) install a reporter that
// carries their configuration; it ends the process with `exitCode` so launchd
// restarts it.

import AriaMCP
import Foundation
import Synchronization
import ServingLib

/// The resident hosts' exit on a dead request gate: log, last-exit report,
/// marker removal and exit 75, behind one installed reporter per gate.
public enum ResidentLivenessExit {
    /// EX_TEMPFAIL in sysexits.h ("temp failure; user is invited to retry";
    /// "temporary failure, indicating something that is not really an
    /// error"). No other exit of either port's hosts uses it (they use 0, 1, 2,
    /// 3, 4 and 64), so the code alone names this exit. The installed (enabled)
    /// LaunchAgents set KeepAlive true, so launchd restarts the process on any
    /// exit and the resident comes back; the disabled bundle plist sets it
    /// false and never auto-starts the host (it is registered, not
    /// bootstrapped, so only a manual start runs it).
    public static let exitCode: Int32 = 75

    /// The process-wide effects every reporter uses. They stay here, not in a
    /// task-local: the reporter runs on the accept thread, where none exists.
    private static let currentEffects = Mutex<Effects>(.production)

    /// Registers a gate liveness reporter; answers false when one was already
    /// registered. Task-local, so `withInstaller` scopes it to one task tree.
    @TaskLocal private static var installer: @Sendable (@escaping @Sendable (GateLivenessFailure) -> Void) -> Bool = {
        installGateLivenessReporter($0)
    }

    /// The reason line, in whole seconds (truncated).
    public static func reason(_ failure: GateLivenessFailure) -> String {
        "gate-liveness: no request completed for \(failure.stalledFor.components.seconds)s "
            + "with the request gate full (bound \(failure.bound.components.seconds)s, "
            + "maxConcurrent \(failure.maxConcurrent), maxQueued \(failure.maxQueued))"
    }

    /// The last-exit report: one line of JSON with sorted keys, the shape of
    /// the daemon's other resident outcomes, which `ProviderLastExit.parse`
    /// reads from the provider log.
    public static func lastExitReport(reason: String, moduleDigest: String) -> String {
        let report = [
            "mode": "resident",
            "moduleDigest": moduleDigest,
            "outcome": "gate-liveness-exit",
            "reason": reason,
        ]
        guard let data = try? JSONSerialization.data(withJSONObject: report, options: [.sortedKeys]) else {
            return #"{"outcome":"gate-liveness-exit"}"#
        }
        return String(decoding: data, as: UTF8.self)
    }

    /// Logs the fatal line, writes the last-exit report, removes the markers
    /// in order, then terminates with `exitCode`.
    public static func end(after failure: GateLivenessFailure, configuration: Configuration, effects: Effects) {
        let reason = reason(failure)
        effects.log("\(configuration.host) fatal: \(reason); exiting \(exitCode) so launchd restarts it")
        effects.writeReport(lastExitReport(reason: reason, moduleDigest: ProviderSelfReport.moduleDigest()))
        for marker in configuration.markers {
            effects.removeFile(marker)
        }
        effects.terminate(exitCode)
    }

    /// Registers a reporter that carries `configuration` through the calling
    /// task's installer (AriaMcpKit's global gate unless an enclosing
    /// `withInstaller` bound another). AriaMcpKit keeps the first reporter per
    /// gate, so a later install does not change what an installed reporter
    /// does. Returns the installer's answer: false when a reporter was already
    /// installed.
    @discardableResult
    public static func install(_ configuration: Configuration) -> Bool {
        installer { failure in report(failure, configuration: configuration) }
    }

    /// The reporter: reads the effects, releases the lock, and hands `end` off
    /// so the accept thread is not blocked.
    static func report(_ failure: GateLivenessFailure, configuration: Configuration) {
        let effects = currentEffects.withLock { $0 }
        effects.handOff { end(after: failure, configuration: configuration, effects: effects) }
    }

    /// Runs `body` with `effects` as the process-wide effects, restoring the
    /// previous ones afterwards, even if `body` throws.
    public static func withEffects<T>(_ effects: Effects, _ body: () async throws -> T) async rethrows -> T {
        let previous = currentEffects.withLock { current in
            let previous = current
            current = effects
            return previous
        }
        defer { currentEffects.withLock { $0 = previous } }
        return try await body()
    }

    /// Runs `body` with `installer` bound for the task tree that runs `body`
    /// (child tasks and `Task {}` inherit it; detached tasks and threads do
    /// not); other tasks keep their own. Tests use it to hand the registered
    /// reporter to a real AriaMcpKit gate and monitor they own, or to register
    /// nothing: the global gate's monitor runs on the real clock with a 900 s
    /// bound, and its reporter is first-wins per process.
    public static func withInstaller<T>(
        _ installer: @escaping @Sendable (@escaping @Sendable (GateLivenessFailure) -> Void) -> Bool,
        _ body: () async throws -> T
    ) async rethrows -> T {
        try await $installer.withValue(installer) { try await body() }
    }
}
