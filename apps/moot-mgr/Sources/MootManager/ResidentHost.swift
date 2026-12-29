// ResidentHost.swift
//
// The long-lived resident host for moot-mgr.
//
// A single process that:
//   1. Owns the MootManager (and therefore the ObserverSink stats store) — it
//      reuses MootManager's store ownership and opens no second store.
//   2. Serves the loopback HTTP read-API (HTTPReadAPI, 127.0.0.1 only), then starts its lane keep-alive.
//   3. Exposes the gated control channel over a Unix domain socket (0600).
//   4. Runs the retention loop on the configured cadence.
//
// One host owns the HTTP listener and control channel (MOOT_MGR SPEC §12):
// HTTP reads (MOOT_MGR SPEC §13), token-gated HTTP control (MOOT_MGR SPEC §14),
// and local control (MOOT_MGR SPEC §15), separated by surface and by auth.
//
// The host is `Sendable`-clean: it composes actors (MootManager, HTTPReadAPI,
// ControlChannel) and holds only value config. The retention loop runs as a
// Task created on this actor; `stop()` cancels it.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

// MARK: - ResidentHost

/// The resident multi-plane host process for moot-mgr.
public actor ResidentHost {

    let config: ResidentHostConfig
    let manager: MootManager
    let admin: EstateAdmin
    /// Shared by the admin's custody and start; tests use in-memory items (R-326, S-348).
    let keyStore: EstateKeyCustody.KeyStoreFactory
    var httpAPI: HTTPReadAPI?
    var control: ControlChannel?
    var retentionTask: Task<Void, Never>?
    /// True only when this host wrote the §12 `mgr.port` file at start. `stop()`
    /// removes the file only when this is set, so an instance whose write failed
    /// never deletes a file another instance wrote.
    var wrotePortFile = false
    let startInstant: Date
    let clock: @Sendable () -> Date

    let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootManager.ResidentHost")

    /// Create a resident host.
    ///
    /// - Parameters:
    ///   - config:       The host configuration (manager + network surfaces).
    ///   - startInstant: The host start time (uptime base). Defaults to now.
    ///   - clock:        Injected clock (retention loop, uptime, and the HTTP read API's
    ///                   snapshot stamps and admin provision instant). Defaults to `Date()`.
    public init(
        config: ResidentHostConfig,
        startInstant: Date = Date(),
        clock: @escaping @Sendable () -> Date = { Date() }
    ) {
        self.init(
            config: config, startInstant: startInstant, clock: clock,
            lifetime: .durable, keyStore: EstateKeyCustody.keychainStore)
    }

    /// Create a host with explicit key custody. Tests pass `.ephemeral` and an
    /// in-memory store factory shared by start and admin custody (R-326, S-348).
    /// The public initializer keeps durable identity keys and Keychain database keys.
    init(
        config: ResidentHostConfig,
        startInstant: Date = Date(),
        clock: @escaping @Sendable () -> Date = { Date() },
        lifetime: EstateLifetime,
        keyStore: @escaping EstateKeyCustody.KeyStoreFactory
    ) {
        self.config = config
        self.manager = MootManager(config: config.manager, daemonBase: config.daemonBase)
        self.admin = EstateAdmin(
            estatesDirectory: config.estatesDirectory,
            postureSource: config.postureSource,
            keychainService: config.estateKeyService,
            lifetime: lifetime,
            keyStore: keyStore)
        self.keyStore = keyStore
        self.startInstant = startInstant
        self.clock = clock
    }
}
