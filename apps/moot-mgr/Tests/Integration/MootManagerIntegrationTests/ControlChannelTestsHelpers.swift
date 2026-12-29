// ControlChannelTestsHelpers.swift
//
// A started host shared by the UDS control channel suites (ControlChannelTests.swift
// and the ControlChannel*Tests.swift files beside it). Temp paths come from
// IntegrationTestSupport.swift.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Helpers

/// Start a host on the given control socket path and return it.
func controlChannelMakeStartedHost(socketPath: String) async throws -> ResidentHost {
    let estates = integrationTempEstatesDir(tag: "moot-mgr-estates")
    let cfg = ResidentHostConfig(
        manager: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-uds"), retentionWindow: 7200),
        httpPort: 0,
        controlToken: controlChannelTestToken,
        controlSocketPath: socketPath,
        estatesDirectory: estates,
        estateKeyService: testEstateKeyService(for: estates),
        postureSource: .defaultEstate
    )
    let host = makeTestHost(config: cfg)
    try await startTestHost(host)
    return host
}
