// NewEstatePostureHostFixtures.swift
//
// Admin and host fixtures of the new-estate posture suites.

#if canImport(Security)
import Testing
import Foundation
import Synchronization
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

// MARK: - Admin and host fixtures

/// A LocusOnly provisioning request, on either backend. LocusOnly wires no Corpus or
/// VectorStore sub-store. `makeStorage` settles the posture and the key before the kit
/// wires anything kind-specific, so the kind does not change what these gates check.
func provisionRequest(
    backend: String,
    name: String = "Posture"
) -> EstateAdminRequest {
    EstateAdminRequest(
        estateName: name,
        kind: "LocusOnly",
        backend: backend,
        zoomWindowLow: 1,
        zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork",
        syncMode: "None",
        owner: "posture-tests")
}

/// An admin engine over the fixture's estates directory. It takes the given posture
/// source and the fixture's key service. The cache is off, so the tests see the
/// storage directly.
func makeAdmin(_ fx: PostureFixture, posture: NewEstatePostureSource) -> EstateAdmin {
    makeTestAdmin(
        estatesDirectory: fx.estates,
        cacheConfig: .disabled,
        postureSource: posture,
        keychainService: fx.service,
        items: fx.items)
}

func hostConfig(_ fx: PostureFixture, posture: NewEstatePostureSource, estates: URL? = nil) -> ResidentHostConfig {
    let base = ResidentHostConfig.fromEnvironment([:], configurationDirectory: fx.scratch)
    let suffix = UUID().uuidString.prefix(8).lowercased()
    return ResidentHostConfig(
        manager: base.manager,
        httpPort: 0,
        controlToken: postureToken,
        controlSocketPath: "/tmp/mm-np-\(suffix).sock",
        estatesDirectory: estates ?? fx.estates,
        httpPortExplicit: true,
        portFileURL: nil,
        httpMaxConnections: nil,
        daemonBase: nil,
        estateKeyService: fx.service,
        postureSource: posture)
}

/// Starts a resident host on `config`, runs `body` while it serves, and stops it on
/// every path. A failed start throws, after the stop.
func withStartedHost(
    _ config: ResidentHostConfig, items: InMemoryDatabaseKeyStore.Items,
    _ body: () async throws -> Void
) async throws {
    let host = makeTestHost(
        config: config,
        items: items,
        startInstant: Date(timeIntervalSince1970: 1000),
        clock: { Date(timeIntervalSince1970: 2000) })
    var failure: Error?
    do {
        try await host.start()
        try await body()
    } catch {
        failure = error
    }
    await host.stop()
    if let failure { throw failure }
}
#endif
