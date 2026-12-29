// SecretSync CloudKit policy reconstruction tests; fixtures in U5PolicyFixture*.swift and U5ScriptedDatabase*.swift.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

@Suite("SecretSync CloudKit policy reconstruction")
struct SecretSyncPolicyReconstructionTests {
    @Test("configured engine creates both SecretSync zones before exposure")
    func configuredEngineCreatesExactZones() async throws {
        let database = U5ScriptedDatabase()
        let storage = try await TwoEstateFixture.makeStorage()
        let actor = CloudKitStateActor(
            containerIdentifier: nil,
            secretSyncDigester: U5PolicyFixture.digester
        )
        await actor.setTestDatabase(database)

        try await actor.enable(
            manifest: TwoEstateFixture.manifest,
            storage: storage
        )

        let batches = await database.savedZoneBatches
        #expect(batches.count == 2)
        #expect(Set(batches[1]) == Set(SecretSyncCloudKitZones.allZoneIDs))
        _ = try await actor.secretSyncPolicyStore()
        _ = try await actor.secretSyncFreshnessTransport()
        await actor.disable()
    }

    @Test("complete exact immutable graph reconstructs the staged entry")
    func completeGraphReconstructs() async throws {
        let fixture = try U5PolicyFixture.make()
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )

        try await store.appendStagedPolicy(fixture.entry)
        let reconstructed = try await store.stagedPolicy(
            for: fixture.entry.commit.scopeID,
            epoch: fixture.entry.commit.policyEpoch
        )

        #expect(reconstructed == fixture.entry)
        #expect(try await store.policyHead(for: fixture.entry.commit.scopeID) == nil)
        #expect(await database.savedHeadCount == 0)
    }

    @Test("full-loss authorization round-trips with credential provenance")
    func recoveryAuthorizationRoundTrips() async throws {
        let fixture = try U5PolicyFixture.make()
        let entry = try U5PolicyFixture.entryWithRecoveryAuthorization(fixture)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )

        try await store.appendStagedPolicy(entry)
        let reconstructed = try await store.reconstructPolicy(
            commitDigest: entry.commit.recordDigest
        )

        #expect(reconstructed == entry)
        #expect(reconstructed.records.recoveryAuthorization != nil)
        #expect(reconstructed.credentials == entry.credentials)
    }

    @Test("missing full-loss authorization remains non-authoritative")
    func missingRecoveryAuthorizationFailsClosed() async throws {
        let fixture = try U5PolicyFixture.make()
        let entry = try U5PolicyFixture.entryWithRecoveryAuthorization(fixture)
        let authorization = try #require(entry.records.recoveryAuthorization)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(entry)
        await database.removeRecord(
            digest: authorization.recordDigest,
            type: .fullLossRecoveryAuthorization
        )

        await #expect(
            throws: SecretSyncCloudKitPolicyStoreError.incompleteRecordSet
        ) {
            _ = try await store.reconstructPolicy(
                commitDigest: entry.commit.recordDigest
            )
        }
    }

    @Test("altered full-loss authorization bytes remain non-authoritative")
    func alteredRecoveryAuthorizationFailsClosed() async throws {
        let fixture = try U5PolicyFixture.make()
        let entry = try U5PolicyFixture.entryWithRecoveryAuthorization(fixture)
        let authorization = try #require(entry.records.recoveryAuthorization)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(entry)
        await database.tamperCanonicalBytes(
            digest: authorization.recordDigest,
            type: .fullLossRecoveryAuthorization
        )

        await #expect(
            throws: SecretSyncCloudKitPolicyStoreError.invalidCanonicalRecord
        ) {
            _ = try await store.reconstructPolicy(
                commitDigest: entry.commit.recordDigest
            )
        }
    }

    @Test("missing cross-zone payload remains non-authoritative")
    func missingPayloadFailsClosed() async throws {
        let fixture = try U5PolicyFixture.make()
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(fixture.entry)
        await database.removeRecord(
            digest: fixture.entry.commit.sealedPayloadDigest,
            type: .sealedPayload
        )

        await #expect(throws: SecretSyncCloudKitPolicyStoreError.incompleteRecordSet) {
            _ = try await store.stagedPolicy(
                for: fixture.entry.commit.scopeID,
                epoch: fixture.entry.commit.policyEpoch
            )
        }
        #expect(try await store.policyHead(for: fixture.entry.commit.scopeID) == nil)
    }

    @Test("unexpected fetch results and tampered bytes fail closed")
    func fetchShapeAndBytesFailClosed() async throws {
        let fixture = try U5PolicyFixture.make()
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(fixture.entry)

        await database.setInjectUnexpectedFetchResult(true)
        await #expect(throws: SecretSyncCloudKitPolicyStoreError.incompleteFetchResults) {
            _ = try await store.reconstructPolicy(
                commitDigest: fixture.entry.commit.recordDigest
            )
        }

        await database.setInjectUnexpectedFetchResult(false)
        await database.tamperCanonicalBytes(
            digest: fixture.entry.commit.policyDigest,
            type: .signedPolicyEpoch
        )
        await #expect(throws: SecretSyncCloudKitPolicyStoreError.invalidCanonicalRecord) {
            _ = try await store.reconstructPolicy(
                commitDigest: fixture.entry.commit.recordDigest
            )
        }
    }

    @Test("same-scope same-epoch staged children are quarantined as a fork")
    func duplicateEpochCandidatesFailClosed() async throws {
        let first = try U5PolicyFixture.make(generationByte: 0x31)
        let second = try U5PolicyFixture.make(generationByte: 0x32)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(first.entry)
        try await store.appendStagedPolicy(second.entry)

        await #expect(throws: SecretSyncCloudKitPolicyStoreError.competingStagedPolicies) {
            _ = try await store.stagedPolicy(
                for: first.entry.commit.scopeID,
                epoch: 1
            )
        }
    }

    @Test("reconstruction includes the policy exact trust-record set")
    func trustSetIsExact() async throws {
        let fixture = try U5PolicyFixture.make()
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(fixture.entry)
        await database.removeRecord(
            digest: try #require(fixture.entry.trustRecords.first).recordDigest,
            type: .deviceTrustRecord
        )

        await #expect(throws: SecretSyncCloudKitPolicyStoreError.incompleteRecordSet) {
            _ = try await store.reconstructPolicy(
                commitDigest: fixture.entry.commit.recordDigest
            )
        }
    }

    @Test("canonically valid wrong-scope and old-recipient graphs reject")
    func crossRecordBindingsReject() async throws {
        let fixture = try U5PolicyFixture.make()
        for entry in [
            try U5PolicyFixture.entryWithWrongPayloadScope(fixture),
            try U5PolicyFixture.entryWithUnauthorizedRecipient(fixture),
        ] {
            let database = U5ScriptedDatabase()
            let store = SecretSyncCloudKitPolicyStore(
                database: database,
                digester: U5PolicyFixture.digester
            )
            try await store.appendStagedPolicy(entry)
            await #expect(
                throws: SecretSyncCloudKitPolicyStoreError.referenceMismatch
            ) {
                _ = try await store.reconstructPolicy(
                    commitDigest: entry.commit.recordDigest
                )
            }
        }
    }

    @Test("purge receipt must bind exactly to its requirement")
    func purgeBindingsReject() async throws {
        let fixture = try U5PolicyFixture.make()
        let entry = try U5PolicyFixture.entryWithInvalidPurgeReceipt(fixture)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(entry)

        await #expect(
            throws: SecretSyncCloudKitPolicyStoreError.referenceMismatch
        ) {
            _ = try await store.reconstructPolicy(
                commitDigest: entry.commit.recordDigest
            )
        }
    }
}
