// SecretSync CloudKit scope-head CAS tests: advancing the head, stale tags, one database, concurrent children.
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension SecretSyncHeadCASTests {
    @Test("only a validator-produced precondition advances the head")
    func validatedPreconditionAdvances() async throws {
        let fixture = try U5PolicyFixture.make()
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(fixture.entry)

        let result = try await store.compareAndAdvance(
            U5PolicyFixture.precondition(fixture, expected: nil)
        )

        #expect(result == .advanced(try #require(await store.policyHead(for: fixture.entry.commit.scopeID))))
        #expect(await database.savedHeadCount == 1)
        #expect(await database.headCASAttemptCount == 1)
    }

    @Test("head never advances when the staged graph is incomplete")
    func incompleteCandidateCannotAdvance() async throws {
        let fixture = try U5PolicyFixture.make()
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(fixture.entry)
        await database.removeRecord(
            digest: fixture.entry.records.sealedPayload.recordDigest,
            type: .sealedPayload
        )

        await #expect(throws: SecretSyncCloudKitPolicyStoreError.self) {
            try await store.compareAndAdvance(
                U5PolicyFixture.precondition(fixture, expected: nil)
            )
        }
        #expect(await database.savedHeadCount == 0)
        #expect(await database.headCASAttemptCount == 0)
    }

    @Test("stale change-tag conflict refetches reconstructs and retries once")
    func staleTagRetriesAfterExactReconstruction() async throws {
        let first = try U5PolicyFixture.make(generationByte: 0x31)
        let second = try U5PolicyFixture.make(previous: first, generationByte: 0x32)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(first.entry)
        _ = try await store.compareAndAdvance(U5PolicyFixture.precondition(first, expected: nil))
        try await store.appendStagedPolicy(second.entry)
        await database.setFailNextHeadCAS(true)

        let result = try await store.compareAndAdvance(
            U5PolicyFixture.precondition(second, expected: first)
        )

        #expect(result == .advanced(try #require(await store.policyHead(for: first.entry.commit.scopeID))))
        let attemptCount = await database.headCASAttemptCount
        #expect(attemptCount == 3)
        #expect(await database.observedDetachedHeadCandidate)
        #expect(await database.observedPreservedHeadChangeTag)
    }

    @Test("policy store cannot split graph reads and head writes across databases")
    func storeOwnsOneDatabaseBoundary() async throws {
        let fixture = try U5PolicyFixture.make()
        let graphDatabase = U5ScriptedDatabase()
        let unrelatedDatabase = U5ScriptedDatabase()
        let unrelatedHead = try SecretSyncCloudKitScopeHead(
            scopeID: fixture.entry.commit.scopeID,
            policyEpoch: 1,
            headCommitDigest: try SecretRecordDigest(
                bytes: Data(repeating: 0xE1, count: 32)
            ),
            policyDigest: try SecretRecordDigest(
                bytes: Data(repeating: 0xE2, count: 32)
            )
        )
        try await unrelatedDatabase.replaceHead(unrelatedHead)
        let store = SecretSyncCloudKitPolicyStore(
            database: graphDatabase,
            digester: U5PolicyFixture.digester
        )
        try await store.appendStagedPolicy(fixture.entry)

        _ = try await store.compareAndAdvance(
            U5PolicyFixture.precondition(fixture, expected: nil)
        )

        #expect(
            try await store.policyHead(for: fixture.entry.commit.scopeID)
                == U5PolicyFixture.precondition(fixture, expected: nil)
                    .candidateHead
        )
        let unrelated = try await SecretSyncHeadCAS(
            database: unrelatedDatabase,
            digester: U5PolicyFixture.digester
        ).currentHead(for: fixture.entry.commit.scopeID)
        #expect(unrelated?.commitDigest == unrelatedHead.headCommitDigest)
    }

    @Test("concurrent epoch children produce one winner and one fork")
    func concurrentChildrenDoNotMerge() async throws {
        let first = try U5PolicyFixture.make(generationByte: 0x31)
        let childA = try U5PolicyFixture.make(previous: first, generationByte: 0x32)
        let childB = try U5PolicyFixture.make(previous: first, generationByte: 0x33)
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester
        )
        for fixture in [first, childA, childB] {
            try await store.appendStagedPolicy(fixture.entry)
        }
        _ = try await store.compareAndAdvance(U5PolicyFixture.precondition(first, expected: nil))

        async let resultA = store.compareAndAdvance(
            U5PolicyFixture.precondition(childA, expected: first)
        )
        async let resultB = store.compareAndAdvance(
            U5PolicyFixture.precondition(childB, expected: first)
        )
        let results = try await [resultA, resultB]

        #expect(results.filter { if case .advanced = $0 { true } else { false } }.count == 1)
        #expect(results.filter { if case .forkDetected = $0 { true } else { false } }.count == 1)
        #expect(await database.savedHeadCount == 1)
    }
}
