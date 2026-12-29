// AriaResident+EnvParsers.swift
import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import Synchronization
import VaultKit

extension AriaResident {
    // MARK: - Env parsers (shared so both binaries parse identically)

    /// HTTP request body cap from `MOOTX01_HTTP_MAX_BODY_BYTES` (default 4 MiB).
    /// MCP `tools/call` bodies can exceed LoopbackHTTP's 64 KiB default, which
    /// would silently truncate.
    public static func httpMaxBodyBytes(env: [String: String] = ProcessInfo.processInfo.environment) -> Int {
        guard let raw = env["MOOTX01_HTTP_MAX_BODY_BYTES"], !raw.isEmpty else { return 4 * 1024 * 1024 }
        guard let value = Int(raw), value > 0 else {
            Logging.stderr.log("AriaResident: MOOTX01_HTTP_MAX_BODY_BYTES='\(raw)' invalid; using 4 MiB default")
            return 4 * 1024 * 1024
        }
        return value
    }

    /// Autonomic governor base tick (ms) from `MOOTX01_BRAIN_TICK_MS` (default 5000).
    /// The loop's sampling resolution, not a cadence — each daemon self-gates on
    /// its own (longer) interval. Clamped to a sane ceiling (1 h).
    public static func brainTickMs(env: [String: String] = ProcessInfo.processInfo.environment) -> Int {
        guard let raw = env["MOOTX01_BRAIN_TICK_MS"], !raw.isEmpty else { return 5000 }
        guard let value = Int(raw), value > 0 else {
            Logging.stderr.log("AriaResident: MOOTX01_BRAIN_TICK_MS='\(raw)' invalid; using 5000ms default")
            return 5000
        }
        return min(value, 3_600_000)
    }

    /// Monitoring-gate poll interval (ms) from `MOOTX01_MONITORING_POLL_MS`
    /// (default 5000, clamped to 1 h to guard the nanosecond conversion).
    public static func monitoringPollMs(env: [String: String] = ProcessInfo.processInfo.environment) -> Int {
        guard let raw = env["MOOTX01_MONITORING_POLL_MS"], !raw.isEmpty else { return 5000 }
        guard let value = Int(raw), value > 0 else {
            Logging.stderr.log("AriaResident: MOOTX01_MONITORING_POLL_MS='\(raw)' invalid; using 5000ms default")
            return 5000
        }
        return min(value, 3_600_000)
    }

    /// Obsidian vault root path from `MOOTX01_VAULT_PATH` (default nil = off).
    ///
    /// When present, `runResidentDaemon` starts a `VaultResidentService`
    /// that continuously syncs the estate with the vault. Off by default.
    ///
    /// Canonicalized via `resolvingSymlinksInPath()`:
    /// the caller MUST pass a canonicalized URL to `VaultResidentService.init`
    /// so symlink traversal at the vault root is detected at startup.
    public static func vaultPath(env: [String: String] = ProcessInfo.processInfo.environment) -> String? {
        guard let raw = env["MOOTX01_VAULT_PATH"], !raw.isEmpty else { return nil }
        return URL(fileURLWithPath: raw).resolvingSymlinksInPath().path
    }

    /// Estate→vault poll interval (s) from `MOOTX01_VAULT_ESTATE_POLL_S` (default 60).
    /// Clamped to [1, 3600]. Controls how often the daemon pushes new exportable
    /// drawers from the estate to the Obsidian vault (estate→vault direction).
    public static func vaultEstatePollSeconds(env: [String: String] = ProcessInfo.processInfo.environment) -> Int {
        guard let raw = env["MOOTX01_VAULT_ESTATE_POLL_S"], !raw.isEmpty else { return 60 }
        guard let value = Int(raw), value > 0 else {
            Logging.stderr.log("AriaResident: MOOTX01_VAULT_ESTATE_POLL_S='\(raw)' invalid; using 60s default")
            return 60
        }
        return min(max(value, 1), 3_600)
    }

    /// Resolve the manager stats-store path for telemetry wiring.
    ///
    /// ## Enable path
    ///
    /// Telemetry is opt-in for the stdio transport (short-lived per-client
    /// processes). For the resident HTTP daemon (`MOOTX01_HTTP_PORT` set), a
    /// default path is computed so telemetry is live out-of-the-box without
    /// any manual configuration.
    ///
    /// Resolution:
    ///
    /// 1. `useDefault` is `false` (stdio mode) → return `nil` (telemetry off).
    ///    Short-lived stdio processes get startup-once install only (no continuous
    ///    monitoring gate), and without an explicit path the caller opts out.
    /// 2. `useDefault` is `true` (resident HTTP mode):
    ///    a. `daemon.stats_store` key in `<config-dir>/config.json`: a
    ///       changeable value operators can edit without rebuilding.
    ///       `mootx01 install` seeds the default when the key is absent;
    ///       `mootx01 upgrade` leaves it untouched.
    ///    b. Fallback: `<config-dir>/moot-mgr/stats.sqlite` (the same file
    ///       `moot-mgr`'s `ManagerConfig` targets when no override is set).
    ///
    /// The store file and its parent directories are created by `StatsStore.open()`
    /// (via SQLiteStorage) — the caller does not need to pre-create them.
    ///
    /// - Parameters:
    ///   - useDefault: When `true`, compute the platform-default path. Pass `true`
    ///                 for resident HTTP mode; `false` for stdio mode.
    ///   - configurationDirectory: The directory that contains `config.json`.
    ///                             Defaults to `Storage.configurationDirectory`.
    ///                             Inject a scratch directory in tests.
    /// - Returns: A path string, or `nil` when telemetry should be off.
    public static func statsStorePath(
        useDefault: Bool = false,
        configurationDirectory: URL = MootProductIdentity.Storage.configurationDirectory
    ) -> String? {
        guard useDefault else {
            // stdio mode: no default — telemetry off unless explicitly configured.
            return nil
        }
        // Resident HTTP mode: step 1 — check the product settings file.
        // `daemon.stats_store` in `config.json` is the operator-editable setting.
        // Reading through the injected directory makes this
        // testable without touching the developer's real configuration file.
        if let overridePath = MootProductIdentity.Settings.load(
            configurationDirectory: configurationDirectory
        ).daemonStatsStore {
            return overridePath
        }
        // Resident HTTP mode: step 2 — computed default. The same path
        // ManagerConfig resolves when the setting is absent, so both processes
        // open the same store out of the box without any operator configuration.
        //
        // macOS (Apple container): ~/Library/Application Support/com.mootx01.ce/moot-mgr/stats.sqlite
        // Swift ships on Apple platforms only.
        return configurationDirectory
            .appendingPathComponent("moot-mgr", isDirectory: true)
            .appendingPathComponent("stats.sqlite", isDirectory: false)
            .path
    }
}
