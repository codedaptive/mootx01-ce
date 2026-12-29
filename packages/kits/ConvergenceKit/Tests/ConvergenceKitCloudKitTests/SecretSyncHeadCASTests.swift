// SecretSync CloudKit scope-head CAS tests: the recovery authorization window.
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

@Suite("SecretSync CloudKit scope-head CAS")
struct SecretSyncHeadCASTests {
    @Test("recovery at the exact signed expiry issues no head write")
    func recoveryExactExpiryRejectsBeforeCAS() async throws {
        let harness = try await U6RecoveryCASHarness.make(now: 2_000)

        await #expect(
            throws: SecretSyncHeadCASError.recoveryAuthorizationExpired
        ) {
            _ = try await harness.store.compareAndAdvance(
                harness.fixture.precondition
            )
        }

        #expect(
            await harness.database.headCASAttemptCount
                == harness.attemptsBeforeRecovery
        )
        #expect(
            try await harness.store.policyHead(
                for: harness.fixture.entry.commit.scopeID
            ) == harness.fixture.precondition.expectedHead
        )

        let later = try await U6RecoveryCASHarness.make(now: 2_001)
        await #expect(
            throws: SecretSyncHeadCASError.recoveryAuthorizationExpired
        ) {
            _ = try await later.store.compareAndAdvance(
                later.fixture.precondition
            )
        }
        #expect(
            await later.database.headCASAttemptCount
                == later.attemptsBeforeRecovery
        )
    }

    @Test("recovery accepts issuedAt and rejects authority time before it")
    func recoveryHalfOpenLowerBoundIsExact() async throws {
        let valid = try await U6RecoveryCASHarness.make(now: 1_000)
        #expect(
            try await valid.store.compareAndAdvance(
                valid.fixture.precondition
            ) == .advanced(valid.fixture.precondition.candidateHead)
        )
        #expect(
            await valid.database.headCASAttemptCount
                == valid.attemptsBeforeRecovery + 1
        )

        let early = try await U6RecoveryCASHarness.make(now: 999)
        await #expect(
            throws: SecretSyncHeadCASError.recoveryAuthorizationNotYetValid
        ) {
            _ = try await early.store.compareAndAdvance(
                early.fixture.precondition
            )
        }
        #expect(
            await early.database.headCASAttemptCount
                == early.attemptsBeforeRecovery
        )
    }

    @Test("recovery capability binds the exact authorization and candidate")
    func recoveryCapabilityBindsSignedWindowAndCandidate() throws {
        let fixture = try U6RecoveryPolicyFixture.make()
        let capability = try #require(
            fixture.precondition.recoveryPublicationCapability
        )
        let authorization = try #require(
            fixture.entry.records.recoveryAuthorization
        )

        #expect(capability.recoveryAuthorizationDigest == authorization.recordDigest)
        #expect(capability.scopeID == fixture.precondition.candidateHead.scopeID)
        #expect(
            capability.candidateCommitDigest
                == fixture.precondition.candidateHead.commitDigest
        )
        #expect(capability.requestID == authorization.intent.challenge.requestID)
        #expect(capability.sessionID == authorization.intent.challenge.sessionID)
        #expect(capability.issuedAtMilliseconds == 1_000)
        #expect(capability.expiresAtMilliseconds == 2_000)
        #expect(
            capability.matches(
                authorization: authorization,
                candidateHead: fixture.precondition.candidateHead
            )
        )
    }
}
