import Foundation
import Testing
@testable import ConvergenceKit

@Suite("SecretSync protocol contracts")
struct SecretSyncProtocolContractTests {
    @Test("signing and key-agreement custody remain type-distinct")
    func keyCustodyRolesRemainSeparated() async throws {
        let fixture = try keyCustodyFixture()
        try await expectKeyCustodyLookups(fixture)
        try await expectKeyCustodyProofs(fixture)
    }

    @Test("approved-device and global-group snapshots preserve exact membership")
    func trustSnapshotsAreExactAndGloballyScoped() async throws {
        let fixture = try trustSnapshotFixture()
        try await expectExactTrustSnapshot(fixture)
        let futureCredential = try trustedCredential(3)
        #expect(
            fixture.snapshot.credential(for: futureCredential.credentialID)
                == nil
        )
        #expect(
            fixture.group.memberCredentialIDs.contains(
                futureCredential.credentialID
            )
                == false
        )
        expectFutureCredentialRejected(
            snapshot: fixture.snapshot,
            futureCredential: futureCredential
        )
        expectMismatchedTrustRecordRejected(
            credential: fixture.first,
            otherDevice: fixture.second.deviceID
        )
    }

    @Test("policy entries retain signed commits required for rehydration")
    func policyEntriesRetainCommits() async throws {
        let entry = try policyStoreEntry()
        let revoked = try #require(
            entry.trustRecords.first { $0.trustState == .revoked }
        )
        #expect(
            entry.records.signedPolicy.policy.trustedDeviceRecordDigests
                .contains(revoked.recordDigest)
        )
        #expect(revoked.credentialID == fixtureCredentialID(806))
    }

    @Test("policy CAS requires the exact staged validator-produced candidate")
    func policyCompareAndAdvanceIsMonotonic() async throws {
        let entry = try policyStoreEntry()
        let snapshot = try authoritativeSnapshotFixture(for: entry)
        let precondition = try SecretPolicyAdvancePrecondition(
            expectedHead: nil,
            candidateEntry: entry,
            validatedSnapshot: snapshot
        )
        #expect(precondition.recoveryPublicationCapability == nil)
        let store = PolicyStoreFake()
        #expect(
            await store.cancelRecoveryAdvance(precondition) == .notRecovery
        )
        await #expect(throws: SecretSyncInterfaceError.self) {
            try await store.compareAndAdvance(precondition)
        }
        try await store.appendStagedPolicy(
            policyStoreEntry(seed: 900, byte: 0x90)
        )
        await #expect(throws: SecretSyncInterfaceError.self) {
            try await store.compareAndAdvance(precondition)
        }
        try await store.appendStagedPolicy(entry)
        #expect(
            try await store.compareAndAdvance(precondition)
                == .advanced(precondition.candidateHead)
        )
        let hydrated = try #require(
            try await store.unvalidatedHeadPolicy(
                for: entry.commit.scopeID,
                epoch: entry.commit.policyEpoch
            )
        )
        #expect(hydrated.commit == snapshot.commit)
        #expect(hydrated.records == snapshot.records)
        #expect(hydrated.trustRecords == snapshot.trustedDeviceRecords)
    }

    @Test("purge receipts are category-idempotent and admission defaults closed")
    func purgeReceiptsAreIdempotentAndFailClosed() async throws {
        let requirement = try purgeRequirement()
        let receipt = try purgeReceipt(for: requirement)
        let categoryReceipt = try PurgeArtifactCategoryReceipt(
            requirement: requirement,
            category: .plaintext,
            signedReceipt: receipt
        )
        let store = PurgeStoreFake(requirement: requirement)
        try await expectIdempotentPurgeRecording(
            store: store,
            requirement: requirement,
            categoryReceipt: categoryReceipt
        )
        expectPendingPurgeBlocksAdmission(requirement)
        try expectMismatchedPurgeBindingsRejected(requirement)
        let unreachable = NeverReconnectedPurgeFact(
            requirementDigest: requirement.recordDigest,
            targetCredentialID: requirement.targetCredentialID
        )
        #expect(unreachable.requirementDigest == requirement.recordDigest)
        #expect(receipt.status == .completed)
    }

    @Test("recovery is global break-glass and rotation requires a new generation")
    func recoveryContractsRequireFreshGenerationAndExternalAnchor() async throws {
        let fixture = try recoveryContractFixture()
        try await expectRecoveryOperations(fixture)
        expectRecoveryGenerationReuseRejected(fixture)
    }
}
