// ResidentHostConfig+Environment.swift
//
// Environment variable names and defaults, and resolving a config from the environment.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

extension ResidentHostConfig {
    // MARK: - Environment variable names / defaults

    /// Env var overriding the loopback HTTP read-API port.
    public static let httpPortEnvKey = "MOOT_MGR_HTTP_PORT"
    /// Env var supplying the bearer token gating the HTTP control surface.
    public static let controlTokenEnvKey = "MOOT_MGR_CONTROL_TOKEN"
    /// Env var overriding the UDS control-socket path.
    public static let controlSocketEnvKey = "MOOT_MGR_CONTROL_SOCKET"
    /// Env var overriding the admin-plane estates directory.
    public static let estatesDirEnvKey = "MOOT_MGR_ESTATES_DIR"

    /// How many ports above the default the host will try when the port was
    /// not explicitly requested (spec §12: default hunts upward; explicit is
    /// exact).
    public static let huntRange: UInt16 = 100

    /// Default loopback HTTP port for the read-API.
    public static let defaultHTTPPort: UInt16 = 4200

    /// Resolve a resident-host config from the environment, reusing
    /// `ManagerConfig.fromEnvironment()` for the store/retention parts.
    ///
    /// The control socket defaults next to the store file
    /// (<store-dir>/control.sock). The control token has NO default — if the
    /// env var is absent, an empty token is returned. A token shorter than 16
    /// characters is rejected by `HTTPReadAPI.isAuthorized`, so either way the
    /// HTTP control surface is disabled (the UDS, gated by 0600, still works).
    ///
    /// - Parameter environment: The environment map (injectable for tests).
    /// - Returns: A resolved `ResidentHostConfig`.
    public static func fromEnvironment(
        _ environment: [String: String] = ProcessInfo.processInfo.environment,
        configurationDirectory: URL = EstateCatalog.configurationDirectory
    ) -> ResidentHostConfig {
        // Thread the configurationDirectory into ManagerConfig so tests can inject
        // a scratch dir without touching the developer's real config.json.
        let manager = ManagerConfig.fromEnvironment(environment,
            configurationDirectory: configurationDirectory)
        let portExplicit = !(environment[httpPortEnvKey] ?? "").isEmpty
        let port = environment[httpPortEnvKey].flatMap { UInt16($0) } ?? defaultHTTPPort
        let token = environment[controlTokenEnvKey] ?? ""
        let socket = environment[controlSocketEnvKey]
            ?? manager.storeURL.deletingLastPathComponent()
                .appendingPathComponent("control.sock", isDirectory: false).path
        // Admin estates default to a sibling "estates" directory of the stats
        // store, so a fresh install provisions estates beside the manager's data.
        let estatesDir = environment[estatesDirEnvKey].map { URL(fileURLWithPath: $0, isDirectory: true) }
            ?? manager.storeURL.deletingLastPathComponent()
                .appendingPathComponent("estates", isDirectory: true)
        return ResidentHostConfig(
            manager: manager,
            httpPort: port,
            controlToken: token,
            controlSocketPath: socket,
            estatesDirectory: estatesDir,
            httpPortExplicit: portExplicit,
            portFileURL: ResidentHost.defaultPortFileURL,
            estateKeyService: MootProductIdentity.Keychain.estateKeyService,
            postureSource: .defaultEstate
        )
    }
}
