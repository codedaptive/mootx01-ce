// SecretSync CloudKit scope-head CAS tests: restart reconstruction and predecessor-chain bindings.
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension SecretSyncHeadCASTests {
    @Test("restart reconstructs the head-referenced policy from durable state")
    func restartUsesHeadNotCache() async throws {
        let fixture = try U5PolicyFixture.make()
        let database = U5ScriptedDatabase()
        var store: SecretSyncCloudKitPolicyStore? = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store?.appendStagedPolicy(fixture.entry)
        _ = try await store?.compareAndAdvance(U5PolicyFixture.precondition(fixture, expected: nil))
        store = nil

        let restarted = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        let hydrated = try await restarted.unvalidatedHeadPolicy(
            for: fixture.entry.commit.scopeID,
            epoch: 1
        )

        // Hydration after restart rebuilds the graph from the durable head, not from a cache.
        // The store reports what it proved, and it does not prove authority.
        let reconstructed = try #require(hydrated)
        #expect(reconstructed.commit == fixture.entry.commit)
        #expect(reconstructed.records.state == .staged)
        #expect(reconstructed.records.state != .committed)
        #expect(reconstructed.records.signedPolicy == fixture.entry.records.signedPolicy)
        #expect(reconstructed.records.sealedPayload == fixture.entry.records.sealedPayload)
        #expect(reconstructed.records.recipientEnvelopes == fixture.entry.records.recipientEnvelopes)
        #expect(reconstructed.records.recoveryEnvelope == fixture.entry.records.recoveryEnvelope)
        #expect(reconstructed.trustRecords == fixture.entry.trustRecords)
    }

    @Test("predecessor chain rejects invalid structural authority bindings")
    func predecessorAuthorityBindingsReject() async throws {
        let first = try U5PolicyFixture.make(generationByte: 0x31)
        let second = try U5PolicyFixture.make(
            previous: first,
            generationByte: 0x32
        )
        let invalidEntries = try [
            U5PolicyFixture.entryWithWrongPredecessorPolicy(second),
            U5PolicyFixture.entryReusingGeneration(
                second,
                predecessor: first
            ),
            U5PolicyFixture.entryWithExtraPurgeTarget(
                second,
                predecessor: first
            ),
        ]
        for invalid in invalidEntries {
            let database = U5ScriptedDatabase()
            let store = SecretSyncCloudKitPolicyStore(
                database: database,
                digester: U5PolicyFixture.digester
            )
            try await store.appendStagedPolicy(first.entry)
            try await store.appendStagedPolicy(invalid)
            try await database.replaceHead(
                SecretSyncCloudKitScopeHead(
                    scopeID: invalid.commit.scopeID,
                    policyEpoch: invalid.commit.policyEpoch,
                    headCommitDigest: invalid.commit.recordDigest,
                    policyDigest: invalid.commit.policyDigest
                )
            )

            await #expect(
                throws: SecretSyncCloudKitPolicyStoreError.referenceMismatch
            ) {
                _ = try await store.unvalidatedHeadPolicy(
                    for: invalid.commit.scopeID,
                    epoch: invalid.commit.policyEpoch
                )
            }
        }
    }

    @Test("malformed maximum predecessor epoch rejects without trapping")
    func maximumPredecessorEpochRejects() async throws {
        let first = try U5PolicyFixture.make(generationByte: 0x31)
        let second = try U5PolicyFixture.make(
            previous: first,
            generationByte: 0x32
        )
        let chain = try U5PolicyFixture.overflowPredecessorChain(second)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(chain.predecessor)
        try await store.appendStagedPolicy(chain.child)
        try await database.replaceHead(
            SecretSyncCloudKitScopeHead(
                scopeID: chain.child.commit.scopeID,
                policyEpoch: chain.child.commit.policyEpoch,
                headCommitDigest: chain.child.commit.recordDigest,
                policyDigest: chain.child.commit.policyDigest
            )
        )

        await #expect(
            throws: SecretSyncCloudKitPolicyStoreError.referenceMismatch
        ) {
            _ = try await store.unvalidatedHeadPolicy(
                for: chain.child.commit.scopeID,
                epoch: chain.child.commit.policyEpoch
            )
        }
    }

    @Test("genesis rejects purge evidence without a superseded generation")
    func genesisPurgeRejects() async throws {
        let fixture = try U5PolicyFixture.make()
        let invalid = try U5PolicyFixture.entryWithExtraPurgeTarget(
            fixture,
            predecessor: fixture
        )
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(invalid)
        try await database.replaceHead(
            SecretSyncCloudKitScopeHead(
                scopeID: invalid.commit.scopeID,
                policyEpoch: 1,
                headCommitDigest: invalid.commit.recordDigest,
                policyDigest: invalid.commit.policyDigest
            )
        )

        await #expect(
            throws: SecretSyncCloudKitPolicyStoreError.referenceMismatch
        ) {
            _ = try await store.unvalidatedHeadPolicy(
                for: invalid.commit.scopeID,
                epoch: 1
            )
        }
    }
}
