import Foundation

/// Validator-bound authority for one final full-loss recovery publication.
///
/// The type deliberately has no public initializer. A caller can retain or
/// copy the value embedded in a policy precondition, but cannot manufacture a
/// different authorization, session, time window, or candidate binding.
public struct SecretRecoveryPublicationCapability: Sendable, Hashable {
    public let recoveryAuthorizationDigest: SecretRecordDigest
    public let scopeID: SecretScopeID
    public let candidatePolicyEpoch: UInt64
    public let candidateCommitDigest: SecretRecordDigest
    public let candidatePolicyDigest: SecretRecordDigest
    public let requestID: UUID
    public let challengeID: UUID
    public let sessionID: UUID
    public let issuedAtMilliseconds: UInt64
    public let expiresAtMilliseconds: UInt64

    init(
        authorization: FullLossRecoveryAuthorization,
        candidateHead: SecretPolicyStoreHead
    ) {
        let challenge = authorization.intent.challenge
        self.recoveryAuthorizationDigest = authorization.recordDigest
        self.scopeID = candidateHead.scopeID
        self.candidatePolicyEpoch = candidateHead.policyEpoch
        self.candidateCommitDigest = candidateHead.commitDigest
        self.candidatePolicyDigest = candidateHead.policyDigest
        self.requestID = challenge.requestID
        self.challengeID = challenge.challengeID
        self.sessionID = challenge.sessionID
        self.issuedAtMilliseconds = challenge.issuedAtMilliseconds
        self.expiresAtMilliseconds = challenge.expiresAtMilliseconds
    }

    /// Confirms that reconstructed CloudKit authority still agrees with every
    /// value captured when the validator-produced precondition was created.
    public func matches(
        authorization: FullLossRecoveryAuthorization,
        candidateHead: SecretPolicyStoreHead
    ) -> Bool {
        let challenge = authorization.intent.challenge
        return recoveryAuthorizationDigest == authorization.recordDigest
            && scopeID == candidateHead.scopeID
            && candidatePolicyEpoch == candidateHead.policyEpoch
            && candidateCommitDigest == candidateHead.commitDigest
            && candidatePolicyDigest == candidateHead.policyDigest
            && requestID == challenge.requestID
            && challengeID == challenge.challengeID
            && sessionID == challenge.sessionID
            && issuedAtMilliseconds == challenge.issuedAtMilliseconds
            && expiresAtMilliseconds == challenge.expiresAtMilliseconds
    }
}
