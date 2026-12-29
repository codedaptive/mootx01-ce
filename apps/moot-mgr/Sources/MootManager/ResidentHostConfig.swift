// ResidentHostConfig.swift
//
// Configuration for the resident host.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

// MARK: - ResidentHostConfig

/// Configuration for the resident host: the manager config plus the host's own
/// network surfaces (HTTP port, control token, UDS path).
public struct ResidentHostConfig: Sendable {
    /// The manager (store + retention) configuration.
    public let manager: ManagerConfig
    /// TCP port for the loopback HTTP read-API (0 = OS-assigned, handy for tests).
    public let httpPort: UInt16
    /// Bearer token gating the HTTP control surface. Must be >= 16 chars to be
    /// honoured (see `HTTPReadAPI.isAuthorized`).
    public let controlToken: String
    /// Filesystem path for the gated control UDS (bound, then chmod'd to 0600 before listen).
    public let controlSocketPath: String
    /// Directory under which the admin plane creates SQLite-backed estate stores
    /// (one file per estate). The admin engine (`EstateAdmin`) provisions real
    /// MOOTs here through GLK. Defaults beside the stats store
    /// (<store-dir>/estates). InMemory estates do not touch it.
    public let estatesDirectory: URL
    /// Whether `httpPort` was explicitly requested (env/flag). Explicit means
    /// exact — a busy port fails. When false (the built-in default), `start`
    /// hunts upward from `httpPort` to the first bindable port (spec §12).
    public let httpPortExplicit: Bool
    /// Where to maintain the §12 `mgr.port` file, or nil to maintain none. The
    /// production `fromEnvironment` path passes `defaultPortFileURL`; memberwise
    /// (test/embedded) hosts pass nil or a scratch path, so parallel tests never
    /// touch the live machine's port file.
    public let portFileURL: URL?
    /// Override for the HTTP concurrency cap. `nil` means use the default
    /// (`MootMgrMaxLoopbackConnections` / env var). Set only in tests that need
    /// precise cap control without mutating the process environment.
    public let httpMaxConnections: Int?
    /// Optional ARIA_MCP base URL passed to the host's manager. When nil, the
    /// manager resolves `ARIA_MCP_API_BASE` once at init, then falls back to
    /// `http://127.0.0.1:4242`. Tests can inject a per-host base without changing
    /// the process environment.
    public let daemonBase: String?
    /// Keychain service of the estates directory's key item. The production
    /// resolver uses `MootProductIdentity.Keychain.estateKeyService`; a test
    /// passes its own service so it never reaches the production item.
    public let estateKeyService: String
    /// Where a new SQLite estate's at-rest posture is read from. The production
    /// resolver uses `.defaultEstate`: the manifest of the catalog record named
    /// `default` (S-222) decides, and only a readable `plaintext` gives plaintext.
    public let postureSource: NewEstatePostureSource

    /// Create a host configuration. `estateKeyService` and `postureSource` have no
    /// defaults, so every caller names the key custody and the posture it runs under.
    public init(
        manager: ManagerConfig,
        httpPort: UInt16,
        controlToken: String,
        controlSocketPath: String,
        estatesDirectory: URL,
        httpPortExplicit: Bool = true,
        portFileURL: URL? = nil,
        httpMaxConnections: Int? = nil,
        daemonBase: String? = nil,
        estateKeyService: String,
        postureSource: NewEstatePostureSource
    ) {
        self.manager = manager
        self.httpPort = httpPort
        self.controlToken = controlToken
        self.controlSocketPath = controlSocketPath
        self.estatesDirectory = estatesDirectory
        self.httpPortExplicit = httpPortExplicit
        self.portFileURL = portFileURL
        self.httpMaxConnections = httpMaxConnections
        self.daemonBase = daemonBase
        self.estateKeyService = estateKeyService
        self.postureSource = postureSource
    }

    /// The private paths a fatal line must not print (`FatalLine`): the manager's
    /// paths, the estates directory, the directory the key step reports
    /// (`EstateKeyCustody.keyDirectory(for:)`, symbolic links resolved), the
    /// control socket, the port file when there is one, and the home directory
    /// (the root of the default locations). Each is followed by its
    /// symlink-resolved form when that differs, since an error can name either.
    /// "Differs" is compared as UTF-8 bytes: `String ==` calls an NFC and an NFD
    /// spelling equal, and the resolved form would then be dropped.
    public var privatePaths: [String] {
        var direct = manager.privatePaths
        direct.append(estatesDirectory.path)
        direct.append(EstateKeyCustody.keyDirectory(for: estatesDirectory).path)
        direct.append(controlSocketPath)
        if let portFileURL { direct.append(portFileURL.path) }
        direct.append(NSHomeDirectory())
        var paths: [String] = []
        for path in direct where !path.isEmpty {
            paths.append(path)
            let resolved = URL(fileURLWithPath: path).resolvingSymlinksInPath().path
            if !resolved.utf8.elementsEqual(path.utf8) { paths.append(resolved) }
        }
        return paths
    }
}
