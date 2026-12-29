// UpgradeAgentsHold.swift
//
// Holds the resident daemon, the daemon provider bundle (when the hold has
// one) and the management console down while `mootx01 upgrade` places
// binaries and converges, and restarts them once afterwards.
// Every stop is always attempted; if any job will not stop, nothing is
// placed and the jobs are restarted, so the upgrade never swaps a binary
// under a running job.

import Foundation

public struct UpgradeAgentsHold: Sendable {
    public var stopDaemon: @Sendable () -> Bool
    /// Nil when the hold does not cover the provider bundle.
    public var stopBundle: (@Sendable () -> Bool)?
    public var stopManager: @Sendable () -> Bool
    /// Called before `restart`, and only when `stopBundle` returned true.
    public var restartBundle: (@Sendable () -> Void)?
    public var restart: @Sendable () -> Void

    /// The parent upgrade sets this in its convergence child's environment
    /// while the hold has the agents stopped.
    public static let childEnvironmentKey = "MOOTX01_UPGRADE_AGENTS_HELD"

    public init(
        stopDaemon: @escaping @Sendable () -> Bool,
        stopBundle: (@Sendable () -> Bool)? = nil,
        stopManager: @escaping @Sendable () -> Bool,
        restartBundle: (@Sendable () -> Void)? = nil,
        restart: @escaping @Sendable () -> Void
    ) {
        self.stopDaemon = stopDaemon
        self.stopBundle = stopBundle
        self.stopManager = stopManager
        self.restartBundle = restartBundle
        self.restart = restart
    }

    /// Stop the daemon, the bundle and the manager, run `body`, and restart
    /// exactly once: the bundle first if it was stopped, then `restart`. A
    /// refused stop restarts at once and throws `StopRefused` without running
    /// `body`; otherwise the restart follows `body` whether it returns or
    /// throws, and its value or error passes through unchanged.
    public func around<T>(
        emit: (String) -> Void = { print($0) },
        _ body: () async throws -> T
    ) async throws -> T {
        emit("Stopping background services before placing binaries…")
        let daemonStopped = stopDaemon()
        emit(daemonStopped
            ? "  ✓ resident daemon stopped (\(MootPaths.daemonLabel))"
            : "  ✗ resident daemon would not stop (\(MootPaths.daemonLabel))")
        let bundleStopped = stopBundle.map { stop in
            let stopped = stop()
            emit(stopped
                ? "  ✓ daemon provider bundle stopped (\(DaemonBundle.launchAgentLabel))"
                : "  ✗ daemon provider bundle would not stop (\(DaemonBundle.launchAgentLabel))")
            return stopped
        }
        let managerStopped = stopManager()
        emit(managerStopped
            ? "  ✓ management console stopped (\(MootPaths.launchAgentLabel))"
            : "  ✗ management console would not stop (\(MootPaths.launchAgentLabel))")
        let restartStopped = {
            if bundleStopped == true { restartBundle?() }
            restart()
        }
        guard daemonStopped, bundleStopped != false, managerStopped else {
            restartStopped()
            throw StopRefused(labels: (daemonStopped ? [] : [MootPaths.daemonLabel])
                + (bundleStopped == false ? [DaemonBundle.launchAgentLabel] : [])
                + (managerStopped ? [] : [MootPaths.launchAgentLabel]))
        }
        defer { restartStopped() }
        return try await body()
    }
}
