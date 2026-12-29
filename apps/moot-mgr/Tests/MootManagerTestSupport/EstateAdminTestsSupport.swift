// EstateAdminTestsSupport.swift
//
// Helpers both halves of EstateAdminTests use: the unit tests that refuse
// requests before GLK is called and the integration tests that provision
// estates through GLK.

import Foundation
@testable import MootManager

func adminScratchEstatesDir() -> URL {
    FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-admin-\(UUID().uuidString)", isDirectory: true)
}

/// An ephemeral admin over a scratch estates directory for InMemory tests.
func makeScratchAdmin() -> EstateAdmin {
    let directory = adminScratchEstatesDir()
    return makeTestAdmin(
        estatesDirectory: directory,
        postureSource: .encrypted,
        keychainService: testEstateKeyService(for: directory))
}

/// A valid provisioning request for the given kind/backend.
func adminRequest(
    name: String = "Scratch",
    kind: String = "GLK",
    backend: String = "InMemory",
    owner: String = "admin-tests"
) -> EstateAdminRequest {
    EstateAdminRequest(
        estateName: name,
        kind: kind,
        backend: backend,
        zoomWindowLow: 1,
        zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork",
        syncMode: "None",
        owner: owner
    )
}
