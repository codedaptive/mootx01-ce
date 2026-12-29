// ManagerConfig+Environment.swift
//
// Environment resolution for ManagerConfig: the store path from the product
// settings file, the retention window and cadence from environment variables.

import Foundation
import GeniusLocusKit
import MootProductIdentity

extension ManagerConfig {
    // MARK: - Environment resolution

    /// Resolve configuration from the process environment, applying defaults.
    ///
    /// - Store path: `daemon.stats_store` in `config.json` (R6 setting, docs/reference/MOOT_MGR_SPEC.md); otherwise
    ///   `<config-dir>/moot-mgr/stats.sqlite`. No environment override for the store
    ///   path — the setting is the variable.
    /// - `MOOT_MGR_RETENTION_SECONDS` (parseable positive integer) → that window;
    ///   otherwise `defaultRetentionWindow` (7 days). A non-parseable or
    ///   non-positive value falls back to the default (no silent zero window —
    ///   a zero window would roll off everything immediately).
    /// - `MOOT_MGR_RETENTION_CADENCE_SECONDS` → likewise, default 1 hour.
    ///
    /// - Parameters:
    ///   - environment:          The environment map (injectable for tests).
    ///   - configurationDirectory: The directory that contains `config.json`.
    ///                             Defaults to `EstateCatalog.configurationDirectory`.
    ///                             Inject a scratch directory in tests.
    /// - Returns: A resolved `ManagerConfig`.
    public static func fromEnvironment(
        _ environment: [String: String] = ProcessInfo.processInfo.environment,
        configurationDirectory: URL = EstateCatalog.configurationDirectory
    ) -> ManagerConfig {
        let storeURL = resolveStoreURL(configurationDirectory: configurationDirectory)
        let window = resolvePositiveInterval(
            environment[retentionWindowEnvKey],
            default: defaultRetentionWindow
        )
        let cadence = resolvePositiveInterval(
            environment[retentionCadenceEnvKey],
            default: defaultRetentionCadence
        )
        return ManagerConfig(
            storeURL: storeURL,
            retentionWindow: window,
            retentionCadence: cadence
        )
    }

    /// Resolve the store URL: `config.json` setting, else the computed default.
    ///
    /// Precedence (highest to lowest):
    ///   1. `daemon.stats_store` key in `<config-dir>/config.json` (R6 setting, docs/reference/MOOT_MGR_SPEC.md):
    ///      a changeable setting so the daemon and moot-mgr can be redirected to
    ///      a non-default store without rebuilding.
    ///   2. The computed default: `<config-dir>/moot-mgr/stats.sqlite`.
    ///
    /// No environment override — the setting is the variable (W-6, docs/reference/MOOT_MGR_SPEC.md). The
    /// `configurationDirectory` parameter makes the settings read testable
    /// without touching the developer's real file.
    private static func resolveStoreURL(
        configurationDirectory: URL = EstateCatalog.configurationDirectory
    ) -> URL {
        // R6 (docs/reference/MOOT_MGR_SPEC.md): check the product settings file
        // before falling back to the default.
        // Reading through the injected directory makes this testable.
        if let configured = MootProductIdentity.Settings.load(
            configurationDirectory: configurationDirectory
        ).daemonStatsStore {
            return URL(fileURLWithPath: configured)
        }
        // Default: <configuration>/moot-mgr/stats.sqlite, the same path
        // AriaResident.statsStorePath computes when the setting is absent,
        // so the daemon and moot-mgr open the same file out of the box.
        return configurationDirectory
            .appendingPathComponent(storeSubdirectory, isDirectory: true)
            .appendingPathComponent(storeFileName, isDirectory: false)
    }

    /// Parse a positive whole-second interval, falling back to `default` on
    /// absent / non-numeric / non-positive input. A non-positive window or
    /// cadence is rejected because zero would roll off all data instantly and
    /// negative is meaningless — fall back rather than silently misbehave.
    private static func resolvePositiveInterval(
        _ raw: String?,
        default fallback: TimeInterval
    ) -> TimeInterval {
        guard let raw, let seconds = Int(raw), seconds > 0 else { return fallback }
        return TimeInterval(seconds)
    }
}
