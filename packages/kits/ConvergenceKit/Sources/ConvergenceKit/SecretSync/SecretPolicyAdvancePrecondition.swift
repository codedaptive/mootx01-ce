import Foundation

/// Exact staged and validator-produced authority for a monotonic policy append.
///
/// External callers cannot construct `SecretControlSnapshot`; they can only
/// supply the snapshot returned by `SecretPolicyValidator`.
public struct SecretPolicyAdvancePrecondition: Sendable, Hashable {
    public let expectedHead: SecretPolicyStoreHead?
    public let candidateEntry: SecretPolicyStoreEntry
    public let validatedSnapshot: SecretControlSnapshot
    public let candidateHead: SecretPolicyStoreHead
    public let predecessorCommitDigest: SecretRecordDigest?
    public let recoveryPublicationCapability:
        SecretRecoveryPublicationCapability?

    public init(
        expectedHead: SecretPolicyStoreHead?,
        candidateEntry: SecretPolicyStoreEntry,
        validatedSnapshot: SecretControlSnapshot
    ) throws {
        let committedRecords = try candidateEntry.records.committedCopy()
        guard
            candidateEntry.records.state == .staged,
            validatedSnapshot.commit == candidateEntry.commit,
            validatedSnapshot.records == committedRecords,
            validatedSnapshot.trustedDeviceRecords
                == candidateEntry.trustRecords
        else {
            throw SecretSyncInterfaceError.invalidPolicyAdvancePrecondition
        }
        let commit = candidateEntry.commit
        let candidateHead = try SecretPolicyStoreHead(
            scopeID: commit.scopeID,
            policyEpoch: commit.policyEpoch,
            commitDigest: commit.recordDigest,
            policyDigest: commit.policyDigest
        )
        let predecessorCommitDigest = commit.predecessorCommitDigest
        if let expectedHead {
            guard
                expectedHead.policyEpoch < UInt64.max,
                candidateHead.scopeID == expectedHead.scopeID,
                candidateHead.policyEpoch == expectedHead.policyEpoch + 1,
                predecessorCommitDigest == expectedHead.commitDigest
            else {
                throw SecretSyncInterfaceError.invalidPolicyAdvancePrecondition
            }
        } else {
            guard
                candidateHead.policyEpoch == 1,
                predecessorCommitDigest == nil
            else {
                throw SecretSyncInterfaceError.invalidPolicyAdvancePrecondition
            }
        }
        let recoveryPublicationCapability:
            SecretRecoveryPublicationCapability?
        if let authorization = candidateEntry.records.recoveryAuthorization {
            let intent = authorization.intent
            guard let expectedHead,
                  commit.recoveryAuthorizationDigest
                    == authorization.recordDigest,
                  intent.scopeID == candidateHead.scopeID,
                  intent.currentCommitDigest == expectedHead.commitDigest,
                  intent.currentPolicyDigest == expectedHead.policyDigest,
                  intent.currentPolicyEpoch == expectedHead.policyEpoch,
                  intent.candidatePolicyEpoch == candidateHead.policyEpoch,
                  intent.candidateGenerationID == commit.generationID,
                  intent.candidateSignedPolicyDigest
                    == candidateHead.policyDigest,
                  intent.recoveryEnvelopeDigest
                    == commit.recoveryEnvelopeDigest,
                  intent.replacementRecoveryRecipient
                    == candidateEntry.records.signedPolicy.policy
                        .recoveryRecipient
            else {
                throw SecretSyncInterfaceError
                    .invalidPolicyAdvancePrecondition
            }
            recoveryPublicationCapability =
                SecretRecoveryPublicationCapability(
                    authorization: authorization,
                    candidateHead: candidateHead
                )
        } else {
            recoveryPublicationCapability = nil
        }
        self.expectedHead = expectedHead
        self.candidateEntry = candidateEntry
        self.validatedSnapshot = validatedSnapshot
        self.candidateHead = candidateHead
        self.predecessorCommitDigest = predecessorCommitDigest
        self.recoveryPublicationCapability = recoveryPublicationCapability
    }
}
