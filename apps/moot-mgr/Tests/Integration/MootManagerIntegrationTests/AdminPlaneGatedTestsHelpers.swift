// AdminPlaneGatedTestsHelpers.swift
//
// Shared helpers for the gated admin-plane suites: a started host on a given UDS
// path and a scratch InMemory provision body. Temp paths and the loopback request
// come from IntegrationTestSupport.swift.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Helpers

let adminPlaneApToken = "0123456789abcdef0123456789abcdef"

func adminPlaneMakeStartedHost(socketPath: String) async throws -> (host: ResidentHost, port: UInt16) {
    let estates = integrationTempEstatesDir(tag: "moot-mgr-ap-estates")
    let cfg = ResidentHostConfig(
        manager: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-ap"), retentionWindow: 7200),
        httpPort: 0,
        controlToken: adminPlaneApToken,
        controlSocketPath: socketPath,
        estatesDirectory: estates,
        daemonBase: try closedLoopbackDaemonBase(),
        estateKeyService: testEstateKeyService(for: estates),
        postureSource: .defaultEstate
    )
    let host = makeTestHost(config: cfg)
    try await startTestHost(host)
    let port = await host.boundHTTPPort()
    return (host, port)
}

/// A provision request body (JSON) for a scratch InMemory estate.
func adminPlaneProvisionBodyJSON(name: String, kind: String = "LocusOnly") -> String {
    let req = EstateAdminRequest(
        estateName: name, kind: kind, backend: "InMemory",
        zoomWindowLow: 1, zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork", syncMode: "None", owner: "ap-tests")
    let data = try! APIJSON.encode(req)
    return String(data: data, encoding: .utf8)!
}
