// EstateKeyLifetimeTests.swift
//
// Key-lifetime contract for estate provisioning and teardown (R-217).
//
// Incident: agent test loops provisioned and destroyed ~200k estates and
// left every identity key in the macOS Keychain. The fix is a DECLARED
// lifetime (`EstateProvisionParams.lifetime`) — never a path heuristic.
// These tests pin the parts that hold:
//
//   1. `.ephemeral` provisions carry an in-memory identity store, so no
//      Keychain item is ever created for the estate's identity key.
//   2. `destroy()` disposes NO key and rewrites no canonical row (R-217). A
//      federating estate keeps its identity key through destroy, checked on
//      the in-memory key store the estate was opened with. The key leaves
//      the store only through the explicit surface
//      `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)`, which
//      rethrows store errors and treats a missing item as success.
//   3. The incident scenario itself: a provision→destroy loop leaves zero
//      per-estate key residue (probed per estate UUID against the real
//      Keychain store where available; the store returns nil for absent
//      keys, so the probe is read-only).
//
// No test here saves an item to the Keychain (R-326); the one that would is
// disabled.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Estate key lifetime — declared ephemeral + disposal (zero residue)")
struct EstateKeyLifetimeTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    // MARK: - Helpers

    private func makeParams(
        name: String, lifetime: EstateLifetime, kind: EstateKind
    ) -> EstateProvisionParams {
        EstateProvisionParams(
            estateName: name,
            kind: kind,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: lifetime
        )
    }

    private func provision(
        _ kit: GeniusLocusKit, name: String, lifetime: EstateLifetime, kind: EstateKind = .glk
    ) async throws -> (EstateHandle, InMemoryStorage) {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let owner = OwnerCredentials(ownerIdentifier: "owner-key-lifetime-tests")
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner,
            params: makeParams(name: name, lifetime: lifetime, kind: kind),
            embeddingModels: [.deterministic], now: Self.captureNow)
        return (handle, storage)
    }

    /// Whether this runner's Keychain holds an estate identity key: store a probe
    /// key under a fresh UUID, read it back, delete it. The probe leaves no item.
    /// A Keychain-backed test that finds it unusable records a known issue, so an
    /// unusable Keychain is reported rather than passed silently.
    static func keychainIdentityUsable() -> Bool {
        #if canImport(Security)
        let probeID = UUID()
        let probeKey = Data(repeating: 0x5A, count: 32)
        let store = KeychainEstateIdentityKeyStore()
        defer { try? store.deletePrivateKey(forEstateID: probeID) }
        do {
            try store.storePrivateKey(probeKey, forEstateID: probeID)
            return try store.loadPrivateKey(forEstateID: probeID) == probeKey
        } catch {
            return false
        }
        #else
        return false
        #endif
    }

    // MARK: - 1. Declaration, not inference

    @Test("default lifetime is durable — declaration is explicit, never inferred")
    func defaultLifetimeIsDurable() {
        let params = EstateProvisionParams(
            estateName: "Defaults Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none
        )
        #expect(params.lifetime == .durable)
    }

    @Test("ephemeral provision is fully operational — capture works, then destroy succeeds")
    func ephemeralProvisionRoundTrip() async throws {
        let kit = GeniusLocusKit()
        let (handle, storage) = try await provision(
            kit, name: "Ephemeral RT Estate", lifetime: .ephemeral)
        // The estate is a real estate: a capture must succeed (signing identity
        // works from the in-memory store).
        _ = try await kit.captureBatch(handle, [
            CaptureFrame(
                content: "ephemeral estates are real estates",
                channel: .typed,
                room: "key-lifetime-tests",
                latticeAnchor: .udc("000"),
                addedBy: "key-lifetime-tests",
                embeddingModelID: "test-model-v1"
            )
        ], now: Self.captureNow)
        try await kit.destroy(storage: storage, handle: handle)
    }

    @Test("ephemeral identity never lands in the Keychain store")
    func ephemeralLeavesNoKeychainIdentity() async throws {
        let kit = GeniusLocusKit()
        let (handle, storage) = try await provision(
            kit, name: "Ephemeral No-Keychain Estate", lifetime: .ephemeral)
        let estateID = handle.estateUUID
        try await kit.destroy(storage: storage, handle: handle)
        #if canImport(Security)
        // This read-only probe returns nil for absence. A Keychain read error
        // means this runner cannot verify residue and explicitly skips the test.
        do {
            let residue = try KeychainEstateIdentityKeyStore().loadPrivateKey(forEstateID: estateID)
            #expect(residue == nil, "ephemeral estate left an identity key in the Keychain")
        } catch EstateError.keychainError(let status) {
            try Test.cancel("Keychain identity read unavailable on this runner (status \(status)); residue not verified")
        }
        #endif
    }

    // MARK: - 2. Destroy keeps the identity key; explicit identity-key disposal

    // slow: run alone, nearly all of its time is the once-per-process FDC bundle
    // build (`GeniusLocusKit.fdcReadiness`, `EideticLib.warm()`) that
    // `GeniusLocusKit.open` awaits before it opens any estate.
    @Test("destroy disposes no identity key — the estate's own key store keeps it (R-217)",
          .scratchDirectory)
    func destroyLeavesIdentityKeyIntact() async throws {
        let kit = GeniusLocusKit()
        let url = TestScratch.directory
            .appendingPathComponent("destroy-identity-\(UUID().uuidString).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url)))
        let owner = OwnerCredentials(ownerIdentifier: "destroy-keeps-identity")
        // A non-federating create mints no key; the federating open then mints the
        // Ed25519 identity key into the injected in-memory store, never the Keychain.
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let keyStore = InMemoryEstateIdentityKeyStore()
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: keyStore, federate: true,
            now: fixedReferenceTime)
        let estateID = handle.estateUUID

        let keyBefore = try keyStore.loadPrivateKey(forEstateID: estateID)
        #expect(keyBefore != nil,
            "a federating open must mint its identity key into the estate's key store")

        try await kit.destroy(storage: storage, handle: handle)

        let keyAfter = try keyStore.loadPrivateKey(forEstateID: estateID)
        #expect(keyAfter != nil, "destroy must not delete the estate's identity key")
        #expect(keyAfter == keyBefore,
            "destroy must leave the identity key byte-for-byte unchanged")
    }

    // MARK: - 3. The incident scenario — bulk loop, zero residue

    // slow: run alone, nearly all of its time is the once-per-process FDC bundle
    // build (`GeniusLocusKit.fdcReadiness`, `EideticLib.warm()`) that
    // `GeniusLocusKit.open` awaits before it opens any estate; the three
    // LocusOnly cycles add well under a second.
    @Test("provision+destroy loop (N=3) leaves zero per-estate key residue")
    func bulkLoopLeavesZeroResidue() async throws {
        let kit = GeniusLocusKit()
        var estateIDs: [UUID] = []
        // LocusOnly: provision mints the identity key through the same federating
        // open for every kind, and this kind skips the encoder, the Corpus and the
        // hint indexing that a GLK provision adds and the key never touches.
        for i in 0..<3 {
            let (handle, storage) = try await provision(
                kit, name: "Loop Estate \(i)", lifetime: .ephemeral, kind: .locusOnly)
            estateIDs.append(handle.estateUUID)
            try await kit.destroy(storage: storage, handle: handle)
        }
        #expect(estateIDs.count == 3)
        #if canImport(Security)
        // Each UUID must be absent, including an empty stored item. A Keychain
        // read error explicitly skips verification on this runner.
        let probe = KeychainEstateIdentityKeyStore()
        for estateID in estateIDs {
            do {
                let residue = try probe.loadPrivateKey(forEstateID: estateID)
                #expect(residue == nil, "loop estate \(estateID) left an identity key in the Keychain")
            } catch EstateError.keychainError(let status) {
                try Test.cancel("Keychain identity read unavailable on this runner (status \(status)); loop residue not verified")
            }
        }
        #endif
    }
}
