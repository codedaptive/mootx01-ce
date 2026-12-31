import CryptoKit
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

// Per-behaviour helpers for the GrantWireFormMigrationTests suite: the 1.16 estate the chain tests
// prepare, and the sign-store-hop-reread round the signature tests verify.

extension GrantWireFormMigrationTests {
    /// A format-1.16 SQLite estate opened through `kit`, holding one grant row
    /// in neither wire form when `unreadable` is set, and none otherwise.
    func chainEstate(_ kit: GeniusLocusKit, _ url: URL, unreadable: Bool)
        async throws -> (handle: EstateHandle, storage: SQLiteStorage, unreadableID: UUID?)
    {
        let owner = OwnerCredentials(ownerIdentifier: "owner-grant-wire-form-chain")
        let storage = try sqlite(url)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let store = try await GrantStore(storage: storage)
        var unreadableID: UUID?
        if unreadable {
            let g = Self.grant(scope: .wholeEstate, lifetime: .permanent, issuedAt: now)
            try await store.insert(g)
            try await Self.setColumns(storage, g.id, scope: "not json", lifetime: #"{"until":{"_0":1}}"#)
            unreadableID = g.id
        }
        try await EstateFormatStore(storage: storage).stamp(.v1_16, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (handle, storage, unreadableID)
    }

    /// Sign `grant` as `issueGrant` does, store it, rewrite its JSON columns to
    /// the given pre-1.17 texts on a 1.16 estate, run the hop, and return
    /// whether the grant read back from a fresh storage verifies, with the
    /// grant read back.
    func verifiesAfterHop(_ unsigned: Grant, scope: String, lifetime: String) async throws -> (Bool, Grant) {
        let key = Curve25519.Signing.PrivateKey()
        let grant = Grant(id: unsigned.id, granteeEstateID: unsigned.granteeEstateID, scope: unsigned.scope,
                          contentLevel: unsigned.contentLevel, lifetime: unsigned.lifetime,
                          custodyMode: unsigned.custodyMode, reSharePermission: unsigned.reSharePermission,
                          inferenceRemainingBudget: unsigned.inferenceRemainingBudget, issuedAt: unsigned.issuedAt,
                          signature: try key.signature(for: unsigned.signingPayload))
        let (directory, url) = try temporaryURL()
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try sqlite(url)
        let store = try await GrantStore(storage: storage)
        try await EstateFormatStore(storage: storage).stamp(.v1_16, now: now)
        try await store.insert(grant)
        try await Self.setColumns(storage, grant.id, scope: scope, lifetime: lifetime)
        await #expect(throws: GrantError.self, "refused before the hop") { _ = try await store.get(id: grant.id) }
        let report = try await GrantWireFormMigration.run(
            storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(report.converted == 1 && report.unreadableIDs.isEmpty)
        await storage.close()
        let reopened = try sqlite(url)
        let read = try #require(try await GrantStore(storage: reopened).get(id: grant.id)).grant
        await reopened.close()
        #expect(read.signature == grant.signature, "the hop does not re-sign")
        return (key.publicKey.isValidSignature(read.signature, for: read.signingPayload), read)
    }
}
