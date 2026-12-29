// Shared test setup for SecretSyncProtocolContractTests: the trust, policy and purge store fakes and the freshness-anchor fake.
import Foundation
@testable import ConvergenceKit

actor TrustStoreFake: SecretSyncTrustStore {
    let snapshot: SecretSyncTrustSnapshot

    init(snapshot: SecretSyncTrustSnapshot) {
        self.snapshot = snapshot
    }

    func trustSnapshot() async throws -> SecretSyncTrustSnapshot {
        snapshot
    }
}

actor PolicyStoreFake: SecretSyncPolicyStore {
    private var currentHead: SecretPolicyStoreHead?
    private var stagedEntry: SecretPolicyStoreEntry?
    private var committedEntry: SecretPolicyStoreEntry?

    func stagedPolicy(
        for scopeID: SecretScopeID,
        epoch: UInt64
    ) async throws -> SecretPolicyStoreEntry? {
        guard
            stagedEntry?.commit.scopeID == scopeID,
            stagedEntry?.commit.policyEpoch == epoch
        else {
            return nil
        }
        return stagedEntry
    }

    // This double keeps the entry `compareAndAdvance` accepted, so what it
    // hands back is material the validator already admitted through the
    // precondition. It still answers under the unvalidated name because the
    // protocol promises the caller nothing about authority — a conformer that
    // happens to hold validated material does not widen the contract.
    func unvalidatedHeadPolicy(
        for scopeID: SecretScopeID,
        epoch: UInt64
    ) async throws -> SecretPolicyStoreEntry? {
        guard
            committedEntry?.commit.scopeID == scopeID,
            committedEntry?.commit.policyEpoch == epoch
        else {
            return nil
        }
        return committedEntry
    }

    func policyHead(
        for scopeID: SecretScopeID
    ) async throws -> SecretPolicyStoreHead? {
        currentHead?.scopeID == scopeID ? currentHead : nil
    }

    func appendStagedPolicy(_ entry: SecretPolicyStoreEntry) async throws {
        stagedEntry = entry
    }

    func compareAndAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async throws -> SecretPolicyAdvanceResult {
        let candidate = precondition.candidateHead
        guard stagedEntry == precondition.candidateEntry else {
            throw SecretSyncInterfaceError.invalidPolicyAdvancePrecondition
        }
        guard precondition.expectedHead == currentHead else {
            guard let currentHead else {
                throw SecretSyncInterfaceError.invalidPolicyAdvancePrecondition
            }
            return .forkDetected(
                currentHead: currentHead,
                competingCommitDigest: candidate.commitDigest
            )
        }
        currentHead = candidate
        committedEntry = try SecretPolicyStoreEntry(
            commit: precondition.validatedSnapshot.commit,
            records: precondition.validatedSnapshot.records,
            credentials: precondition.candidateEntry.credentials,
            trustRecords: precondition.validatedSnapshot.trustedDeviceRecords,
            digester: ProtocolEntryDigester()
        )
        stagedEntry = nil
        return .advanced(candidate)
    }

    func cancelRecoveryAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async -> SecretRecoveryAdvanceCancellationResult {
        precondition.recoveryPublicationCapability == nil
            ? .notRecovery
            : .cancelled
    }
}

actor PurgeStoreFake: SecretSyncPurgeStore {
    let requirement: PurgeRequirement
    private var receipts: [PurgeArtifactReceiptKey: PurgeArtifactCategoryReceipt] = [:]

    init(requirement: PurgeRequirement) {
        self.requirement = requirement
    }

    func pendingRequirements(
        for credentialID: DeviceCredentialID
    ) async throws -> [PurgeRequirement] {
        credentialID == requirement.targetCredentialID ? [requirement] : []
    }

    func recordArtifactReceipt(
        _ receipt: PurgeArtifactCategoryReceipt
    ) async throws -> PurgeArtifactReceiptRecordingResult {
        if let existing = receipts[receipt.key] {
            return .alreadyRecorded(existing)
        }
        receipts[receipt.key] = receipt
        return .recorded
    }

    func admissionSnapshot(
        for credentialID: DeviceCredentialID
    ) async throws -> PurgeAdmissionSnapshot {
        try PurgeAdmissionSnapshot()
    }
}

struct FreshnessAnchorFake: ExternalBootstrapFreshnessAnchor {
    let commitment: SecretBootstrapFreshnessCommitment

    func latestCommitment(
        for scopeID: SecretScopeID
    ) async throws -> SecretBootstrapFreshnessCommitment {
        precondition(scopeID == commitment.scopeID)
        return commitment
    }
}
