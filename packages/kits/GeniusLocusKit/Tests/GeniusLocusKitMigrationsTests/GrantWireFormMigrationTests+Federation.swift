import CryptoKit
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

// GrantWireFormMigrationTests: federation accepts a grant issued before the change and converted
// by the hop.

extension GrantWireFormMigrationTests {
    @Test("federation accepts a grant issued before the change and converted by the hop")
    func federationVerifiesConvertedGrant() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-grant-wire-form")
        let (directory, sourceURL) = try temporaryURL()
        defer { try? FileManager.default.removeItem(at: directory) }
        let requesterURL = directory.appendingPathComponent("requester.sqlite")
        let sourceKeys = InMemoryEstateIdentityKeyStore()
        let requesterStorage = try sqlite(requesterURL)
        _ = try await LocusKit.Estate.create(storage: requesterStorage, owner: owner, now: now)
        let requester = try await kit.open(storage: requesterStorage, owner: owner,
                                           identityKeyStore: InMemoryEstateIdentityKeyStore(), federate: true, now: now)
        let sourceStorage = try sqlite(sourceURL)
        _ = try await LocusKit.Estate.create(storage: sourceStorage, owner: owner, now: now)
        var source = try await kit.open(storage: sourceStorage, owner: owner, identityKeyStore: sourceKeys, federate: true, now: now)

        // Issued between milliseconds with an `until` deadline between
        // milliseconds, then left in the pre-1.17 Swift form on a 1.16 estate.
        let issueNow = Date(timeIntervalSinceReferenceDate: 813_742_920.123_456_7)
        let until = Date(timeIntervalSinceReferenceDate: 813_829_320.555_432_1)
        let issued = try await kit.issueGrant(source, GrantOptions(
            granteeEstateID: requester.estateUUID, scope: .wholeEstate, custodyMode: .handedOver,
            lifetime: .until(until), contentLevel: 0), now: issueNow)
        guard case .until(let signedDeadline) = issued.grant.lifetime else {
            Issue.record("issued lifetime is not until"); return
        }
        try await kit.close(source)
        await sourceStorage.close()
        let raw = try sqlite(sourceURL)
        _ = try await GrantStore(storage: raw)
        try await Self.setColumns(raw, issued.grant.id, scope: try Self.oldJSON(OldScope.wholeEstate),
                                  lifetime: try Self.oldJSON(OldLifetime.until(signedDeadline)))
        try await EstateFormatStore(storage: raw).stamp(.v1_16, now: now)
        #expect(try await GrantWireFormMigration.run(
            storage: raw, admission: mintSchemaUpgradeAdmission(), now: now).converted == 1)
        await raw.close()

        let reopened = try sqlite(sourceURL)
        source = try await kit.open(storage: reopened, owner: owner, identityKeyStore: sourceKeys, federate: true, now: issueNow)
        // Federation reads the grant back from the source's store and verifies
        // its signature against the granter's key (CrossEstateFederation 4.5).
        let result = try await kit.federatedRecall(RecallFrame(filterChain: [.unconfirmed]), from: source,
                                                   requestedBy: requester, now: issueNow.addingTimeInterval(1))
        #expect(result.grant.id == issued.grant.id, "the converted grant authorizes the recall")
        #expect(result.grant.signature == issued.grant.signature, "the hop does not re-sign")
        try await kit.close(source)
        try await kit.close(requester)
        await reopened.close()
        await requesterStorage.close()
    }
}
