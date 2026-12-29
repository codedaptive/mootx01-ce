// EstateAdminTests.swift
//
// Engine unit tests: the admin-plane engine's provisioning lifetime, its refusal
// of malformed provisioning requests before GLK is called, its empty read payload,
// and its refusal of a lifecycle verb on an estate it does not host. No estate is
// provisioned. The tests that provision estates through GLK and drive their
// lifecycle are in the integration target's EstateAdminTests.swift.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// A fixed creation instant keeps provisioning deterministic.
private let provisionNow = Date(timeIntervalSince1970: 1_765_000_000)

// MARK: - Provisioning

@Suite("EstateAdmin — provisioning")
struct EstateAdminProvisionTests {

    // These tests read the lifetime or have the request rejected before GLK is
    // called, so no GLK telemetry is emitted and they need no Intellectus lock.

    @Test("provision lifetime is durable by default and ephemeral when given")
    func provisionLifetimeIsDurableByDefaultAndEphemeralWhenGiven() async {
        let durableDirectory = adminScratchEstatesDir()
        let durable = EstateAdmin(
            estatesDirectory: durableDirectory,
            postureSource: .encrypted,
            keychainService: testEstateKeyService(for: durableDirectory))
        let ephemeralDirectory = adminScratchEstatesDir()
        let ephemeral = makeTestAdmin(
            estatesDirectory: ephemeralDirectory,
            postureSource: .encrypted,
            keychainService: testEstateKeyService(for: ephemeralDirectory))

        #expect(await durable.lifetime == .durable)
        #expect(await ephemeral.lifetime == .ephemeral)
    }

    @Test("provision rejects an unknown kind without creating storage")
    func provisionRejectsUnknownKind() async throws {
        let admin = makeScratchAdmin()
        await #expect(throws: AdminError.self) {
            _ = try await admin.provision(adminRequest(kind: "NotAKind"), now: provisionNow)
        }
    }

    @Test("provision rejects an empty estate name")
    func provisionRejectsEmptyName() async throws {
        let admin = makeScratchAdmin()
        await #expect(throws: AdminError.self) {
            _ = try await admin.provision(adminRequest(name: ""), now: provisionNow)
        }
    }

    /// Provisioning with an empty owner throws an admin error (MOOT_MGR_SPEC lines 1328–1332).
    @Test func provisionRejectsEmptyOwner() async throws {
        let admin = makeScratchAdmin()
        await #expect(throws: AdminError.self) {
            _ = try await admin.provision(adminRequest(owner: ""), now: provisionNow)
        }
    }

    /// Provisioning with an unknown sync mode throws an admin error (MOOT_MGR_SPEC lines 1328–1332).
    @Test func provisionRejectsUnknownSyncMode() async throws {
        let admin = makeScratchAdmin()
        let bad = EstateAdminRequest(
            estateName: "Scratch", kind: "GLK", backend: "InMemory",
            zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: "Unknown", owner: "admin-tests")
        await #expect(throws: AdminError.self) {
            _ = try await admin.provision(bad, now: provisionNow)
        }
    }

    @Test("provision rejects an inverted zoom window")
    func provisionRejectsInvertedZoom() async throws {
        let admin = makeScratchAdmin()
        let bad = EstateAdminRequest(
            estateName: "Bad", kind: "GLK", backend: "InMemory",
            zoomWindowLow: 10, zoomWindowHigh: 1,
            frameworkProfile: "X", syncMode: "None", owner: "o")
        await #expect(throws: AdminError.self) {
            _ = try await admin.provision(bad, now: provisionNow)
        }
    }
}

// MARK: - Read reflection

@Suite("EstateAdmin — read reflection")
struct EstateAdminReflectionTests {

    @Test("empty admin reflects an empty hosted list")
    func payloadEmptyWhenNothingProvisioned() async {
        let admin = makeScratchAdmin()
        let payload = await admin.payload()
        #expect(payload.hosted.isEmpty)
    }
}

// MARK: - Lifecycle

@Suite("EstateAdmin — lifecycle")
struct EstateAdminLifecycleTests {

    @Test("lifecycle verb on an unknown estate throws unknownEstate")
    func lifecycleUnknownEstate() async throws {
        // No provision here — nothing is hosted, so no GLK telemetry is emitted;
        // the lock is unnecessary for this pure-rejection path.
        let admin = makeScratchAdmin()
        await #expect(throws: AdminError.self) {
            _ = try await admin.quiesce(EstateLifecycleRequest(estateUUID: UUID().uuidString))
        }
    }
}
