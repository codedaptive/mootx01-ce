// ManagerConfig.swift
//
// Configuration for the moot-mgr manager process: the stats-store path and
// the retention window. The store path resolves from the product settings file
// (`daemon.stats_store` in `<config-dir>/config.json`) with a computed default
// fallback. The retention window and cadence resolve from environment variables.
//
// Design:
//   - Store path: `daemon.stats_store` in config.json, governed by R6 in
//     docs/reference/MOOT_MGR_SPEC.md, overrides the
//     computed default `<config-dir>/moot-mgr/stats.sqlite`. No env override.
//   - Retention window: env MOOT_MGR_RETENTION_SECONDS overrides; default 7 days.
//   - Retention cadence: env MOOT_MGR_RETENTION_CADENCE_SECONDS overrides;
//     default 1 hour. This is how often the resident retention loop wakes; the
//     CLI runs a one-shot pass instead.

import Foundation
import GeniusLocusKit
import MootProductIdentity

// MARK: - ManagerConfig

/// Resolved configuration for a `MootManager` instance.
///
/// Construct with `ManagerConfig.fromEnvironment()` to apply the documented
/// env overrides and defaults, or call the memberwise initialiser directly
/// in tests for full control.
public struct ManagerConfig: Sendable, Equatable {

    // MARK: - Environment variable names

    /// Env var overriding the retention window, in whole seconds.
    public static let retentionWindowEnvKey = "MOOT_MGR_RETENTION_SECONDS"

    /// Env var overriding the retention-loop cadence, in whole seconds.
    public static let retentionCadenceEnvKey = "MOOT_MGR_RETENTION_CADENCE_SECONDS"

    // MARK: - Defaults

    /// Default retention window: 7 days. Samples older than `now - window`
    /// are rolled off by a retention pass. Seven days keeps a week of
    /// operational history for the dashboard without unbounded growth.
    public static let defaultRetentionWindow: TimeInterval = 7 * 24 * 60 * 60

    /// Default retention cadence: 1 hour. The resident retention loop wakes
    /// this often; the CLI runs a single pass on demand.
    public static let defaultRetentionCadence: TimeInterval = 60 * 60

    /// The configuration-directory subdirectory name and the SQLite file name.
    /// The default store is `<configuration>/moot-mgr/stats.sqlite`, beside the
    /// estate catalog. `daemon.stats_store` in config.json redirects it (see
    /// `resolveStoreURL`).
    public static let storeSubdirectory = "moot-mgr"
    public static let storeFileName = "stats.sqlite"

    // MARK: - Resolved values

    /// Filesystem URL of the SQLite stats store the manager owns.
    public let storeURL: URL

    /// Retention window. A retention pass deletes samples with `ts < now - window`.
    public let retentionWindow: TimeInterval

    /// Retention-loop cadence (how often the resident loop wakes).
    public let retentionCadence: TimeInterval

    // MARK: - Initialisation

    /// Memberwise initialiser for explicit configuration (used by tests).
    ///
    /// - Parameters:
    ///   - storeURL:         Path to the SQLite stats store file.
    ///   - retentionWindow:  Samples older than `now - window` are rolled off.
    ///   - retentionCadence: How often the resident retention loop wakes.
    public init(
        storeURL: URL,
        retentionWindow: TimeInterval = ManagerConfig.defaultRetentionWindow,
        retentionCadence: TimeInterval = ManagerConfig.defaultRetentionCadence
    ) {
        self.storeURL = storeURL
        self.retentionWindow = retentionWindow
        self.retentionCadence = retentionCadence
    }

    /// The private paths a fatal line must not print (`FatalLine`): the store
    /// file and its parent directory, the paths the store open and the
    /// directory creation in `MootManager.start()` can fail on.
    public var privatePaths: [String] {
        [storeURL.path, storeURL.deletingLastPathComponent().path]
    }
}
