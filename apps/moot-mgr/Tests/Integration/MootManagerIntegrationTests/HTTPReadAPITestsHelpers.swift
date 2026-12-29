// HTTPReadAPITestsHelpers.swift
//
// Shared helpers for the loopback HTTP read-API integration suites: a started
// ResidentHost backed by a temp SQLite store. Temp paths and the loopback request
// come from IntegrationTestSupport.swift.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Helpers

/// A valid 32-char control token.
let httpReadAPITestToken = "0123456789abcdef0123456789abcdef"

/// Start a ResidentHost on an OS-assigned port with a seeded store, returning
/// the host and the bound port. The seed runs against the host's owned store.
func httpReadAPIMakeStartedHost(
    seed: (StatsStore) async throws -> Void = { _ in }
) async throws -> (host: ResidentHost, port: UInt16) {
    let estates = integrationTempEstatesDir(tag: "mm-estates")
    let cfg = ResidentHostConfig(
        manager: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-http"), retentionWindow: 1000),
        httpPort: 0,                       // OS-assigned
        controlToken: httpReadAPITestToken,
        controlSocketPath: integrationTempSocketPath(tag: "mm"),
        estatesDirectory: estates,
        daemonBase: try closedLoopbackDaemonBase(),
        estateKeyService: testEstateKeyService(for: estates),
        postureSource: .defaultEstate
    )
    let host = makeTestHost(config: cfg, startInstant: Date(timeIntervalSince1970: 1000),
                            clock: { Date(timeIntervalSince1970: 2000) })
    try await startTestHost(host)
    let store = try await host.managerHandle().statsStore()
    try await seed(store)
    let port = await host.boundHTTPPort()
    return (host, port)
}
