// MootPaths+Daemon.swift
//
// Install-side path constants: the resident daemon's label, plist, stats store and port. Overview: MootPaths.swift.

import Foundation
import MootProductIdentity

extension MootPaths {

    /// launchd job label for the resident mootx01 daemon (the headless HTTP MCP
    /// server + autonomic governor). Distinct from the moot-mgr agent so the two services
    /// load independently.
    public static let daemonLabel: String = MootProductIdentity.Services.daemonLabel

    /// Path of the resident mootx01 daemon LaunchAgent property list.
    ///
    /// - Returns: `<home>/Library/LaunchAgents/com.mootx01.daemon.plist`. Does
    ///   not touch the filesystem.
    public static func daemonPlistURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("LaunchAgents", isDirectory: true)
            .appendingPathComponent("\(daemonLabel).plist", isDirectory: false)
    }

    /// The computed default stats-store path for the resident daemon, with no
    /// settings-file lookup. This is the value `mootx01 install` writes into
    /// `config.json` when the key is absent, and the fallback used by
    /// `daemonStatsStorePath` when no setting is configured.
    ///
    /// - Parameter dataDir: The resolved app-support data directory (`com.mootx01.ce`).
    public static func daemonStatsStoreDefault(dataDir: URL) -> String {
        dataDir
            .appendingPathComponent("moot-mgr", isDirectory: true)
            .appendingPathComponent("stats.sqlite", isDirectory: false)
            .path
    }

    /// The moot-mgr stats-store path the resident daemon uses.
    ///
    /// Precedence (highest to lowest):
    ///   1. `daemon.stats_store` key in `<dataDir>/config.json` (R6 setting): a changeable setting that `mootx01 install` seeds and
    ///      operators can edit.
    ///   2. The computed default: `<dataDir>/moot-mgr/stats.sqlite`, matching
    ///      `ManagerConfig`'s default so the daemon and moot-mgr open the same file.
    ///
    /// - Parameter dataDir: The resolved app-support data directory (`com.mootx01.ce`).
    public static func daemonStatsStorePath(dataDir: URL) -> String {
        if let configured = MootProductIdentity.Settings.load(configurationDirectory: dataDir).daemonStatsStore {
            return configured
        }
        return daemonStatsStoreDefault(dataDir: dataDir)
    }

    /// The resident daemon's loopback HTTP port — the single source of truth for
    /// both the daemon plist's `MOOTX01_HTTP_PORT` and the URL MCP clients are
    /// wired to over HTTP. moot-mgr's dashboard owns 4200; the daemon
    /// owns this.
    public static let defaultResidentPort: Int = 4242

    /// The resident daemon's MCP endpoint URL that HTTP-capable clients are wired
    /// to (so they share the one running daemon + its autonomic governor, rather than
    /// spawning their own stdio instance). The server accepts POST at any path.
    public static var residentEndpointURL: String {
        "http://127.0.0.1:\(defaultResidentPort)"
    }

    /// Path of the daemon's port file (`<dataDir>/daemon.port`). When the
    /// resident daemon starts with `--http`, it writes its bound port here so
    /// clients (query, proxy) can resolve the live port without hard-coding the
    /// default.
    ///
    /// - Parameter dataDir: the resolved app-support data directory.
    /// - Returns: the port-file URL. Does not touch the filesystem.
    public static func daemonPortFileURL(in dataDir: URL) -> URL {
        dataDir.appendingPathComponent("daemon.port", isDirectory: false)
    }

    /// Resolve the resident daemon's actual port: reads `daemon.port` when
    /// present and valid, otherwise falls back to `defaultResidentPort` (4242).
    ///
    /// - Parameter dataDir: the resolved app-support data directory.
    /// - Returns: the TCP port the daemon is expected to be listening on.
    public static func resolvedResidentPort(dataDir: URL) -> Int {
        let portFileURL = daemonPortFileURL(in: dataDir)
        if let portString = try? String(contentsOf: portFileURL, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines),
           let port = Int(portString), port > 0, port < 65536 {
            return port
        }
        return defaultResidentPort
    }
}
