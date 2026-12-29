// SecretSync CloudKit scope-head CAS tests: recovery cancellation, one-shot capability, conflict, ambiguity, restart.
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension SecretSyncHeadCASTests {
    @Test("cancellation during the awaited head fetch prevents issuance")
    func cancellationBeforeFinalBoundaryPreventsCAS() async throws {
        let harness = try await U6RecoveryCASHarness.make(now: 1_500)
        await harness.database.suspendNextHeadFetch(
            scopeID: harness.fixture.entry.commit.scopeID
        )

        let publication = Task {
            try await harness.store.compareAndAdvance(
                harness.fixture.precondition
            )
        }
        await harness.database.waitForHeadFetchSuspension()
        #expect(
            await harness.store.cancelRecoveryAdvance(
                harness.fixture.precondition
            ) == .cancelled
        )
        await harness.database.resumeHeadFetch()

        await #expect(
            throws: SecretSyncHeadCASError.recoveryPublicationCancelled
        ) {
            _ = try await publication.value
        }
        #expect(
            await harness.database.headCASAttemptCount
                == harness.attemptsBeforeRecovery
        )
    }

    @Test("cancellation after issuance reports too late")
    func cancellationAfterIssuanceIsTruthful() async throws {
        let harness = try await U6RecoveryCASHarness.make(now: 1_500)
        await harness.database.setSuspendNextHeadCAS(true)

        async let publication = harness.store.compareAndAdvance(
            harness.fixture.precondition
        )
        await harness.database.waitForHeadCASSuspension()
        #expect(
            await harness.store.cancelRecoveryAdvance(
                harness.fixture.precondition
            ) == .tooLate
        )
        await harness.database.resumeHeadCAS()

        #expect(
            try await publication
                == .advanced(harness.fixture.precondition.candidateHead)
        )
        #expect(
            await harness.database.headCASAttemptCount
                == harness.attemptsBeforeRecovery + 1
        )
    }

    @Test("copied capability cannot issue a second in-flight CAS")
    func copiedCapabilityIsOneShot() async throws {
        let harness = try await U6RecoveryCASHarness.make(now: 1_500)
        await harness.database.setSuspendNextHeadCAS(true)

        async let first = harness.store.compareAndAdvance(
            harness.fixture.precondition
        )
        await harness.database.waitForHeadCASSuspension()
        await #expect(
            throws: SecretSyncHeadCASError.recoveryCapabilityConsumed
        ) {
            _ = try await harness.store.compareAndAdvance(
                harness.fixture.precondition
            )
        }
        await harness.database.resumeHeadCAS()

        #expect(
            try await first
                == .advanced(harness.fixture.precondition.candidateHead)
        )
        #expect(
            await harness.database.headCASAttemptCount
                == harness.attemptsBeforeRecovery + 1
        )
    }

    @Test("recovery conflict terminates without a second CAS")
    func recoveryConflictDoesNotRetry() async throws {
        let harness = try await U6RecoveryCASHarness.make(now: 1_500)
        await harness.database.setFailNextHeadCAS(true)

        await #expect(
            throws: SecretSyncCloudKitPolicyStoreError
                .conditionalWriteConflict
        ) {
            _ = try await harness.store.compareAndAdvance(
                harness.fixture.precondition
            )
        }

        #expect(
            await harness.database.headCASAttemptCount
                == harness.attemptsBeforeRecovery + 1
        )
    }

    @Test("transport ambiguity succeeds only for the exact candidate head")
    func recoveryAmbiguityClassifiesExactCandidateOnly() async throws {
        let accepted = try await U6RecoveryCASHarness.make(now: 1_500)
        await accepted.database.setFailNextHeadCASAmbiguouslyAfterSave(true)
        #expect(
            try await accepted.store.compareAndAdvance(
                accepted.fixture.precondition
            ) == .advanced(accepted.fixture.precondition.candidateHead)
        )
        #expect(
            await accepted.database.headCASAttemptCount
                == accepted.attemptsBeforeRecovery + 1
        )

        let rejected = try await U6RecoveryCASHarness.make(now: 1_500)
        await rejected.database.setFailNextHeadCASTransportBeforeSave(true)
        await #expect(throws: SecretSyncHeadCASError.transportFailure) {
            _ = try await rejected.store.compareAndAdvance(
                rejected.fixture.precondition
            )
        }
        await #expect(
            throws: SecretSyncHeadCASError.recoveryCapabilityConsumed
        ) {
            _ = try await rejected.store.compareAndAdvance(
                rejected.fixture.precondition
            )
        }
        #expect(
            await rejected.database.headCASAttemptCount
                == rejected.attemptsBeforeRecovery + 1
        )
    }

    @Test("restart loses local ledgers but signed expiry remains authoritative")
    func restartReliesOnSignedWindowNotLocalConsumption() async throws {
        let harness = try await U6RecoveryCASHarness.make(now: 1_500)
        await harness.database.setFailNextHeadCASTransportBeforeSave(true)
        await #expect(throws: SecretSyncHeadCASError.transportFailure) {
            _ = try await harness.store.compareAndAdvance(
                harness.fixture.precondition
            )
        }
        let attemptsAfterIssuedFailure = await harness.database
            .headCASAttemptCount

        // A new store intentionally has no process-local consumption state.
        // The signed window under its independently fixed authority clock is
        // the cross-restart control and rejects before another write.
        let restarted = SecretSyncCloudKitPolicyStore(
            database: harness.database,
            digester: U5PolicyFixture.digester,
            recoveryTimeSource: { 2_000 }
        )
        await #expect(
            throws: SecretSyncHeadCASError.recoveryAuthorizationExpired
        ) {
            _ = try await restarted.compareAndAdvance(
                harness.fixture.precondition
            )
        }
        #expect(
            await harness.database.headCASAttemptCount
                == attemptsAfterIssuedFailure
        )
    }

    @Test("competing recovery children commit at most one child")
    func competingRecoveryChildrenCommitOneChild() async throws {
        let first = try U6RecoveryPolicyFixture.make(
            candidateGenerationByte: 0x62
        )
        let second = try U6RecoveryPolicyFixture.make(
            candidateGenerationByte: 0x63
        )
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester,
            recoveryTimeSource: { 1_500 }
        )
        try await store.appendStagedPolicy(first.current.entry)
        _ = try await store.compareAndAdvance(
            U5PolicyFixture.precondition(first.current, expected: nil)
        )
        try await store.appendStagedPolicy(first.entry)
        try await store.appendStagedPolicy(second.entry)
        let attemptsBeforeRecovery = await database.headCASAttemptCount

        async let resultA = store.compareAndAdvance(first.precondition)
        async let resultB = store.compareAndAdvance(second.precondition)
        let results = try await [resultA, resultB]

        #expect(
            results.filter {
                if case .advanced = $0 { return true }
                return false
            }.count == 1
        )
        #expect(
            results.filter {
                if case .forkDetected = $0 { return true }
                return false
            }.count == 1
        )
        let recoveryAttempts = await database.headCASAttemptCount
            - attemptsBeforeRecovery
        // Both separately authorized children may reach CloudKit before the
        // first response returns. Conditional CAS still permits exactly one
        // committed child, and neither capability is reissued.
        #expect((1...2).contains(recoveryAttempts))
        let head = try #require(
            try await store.policyHead(for: first.entry.commit.scopeID)
        )
        #expect([
            first.precondition.candidateHead,
            second.precondition.candidateHead,
        ].contains(head))
    }
}
