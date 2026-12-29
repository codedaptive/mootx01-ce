import Foundation

// Over 150 lines: the stored properties and designated init, with the private CodingKeys and
// init(from:), stay in the type's own file; together they pass 150 lines and no single member does.

/// Complete break-glass intent signed by the current recovery authorization key.
public struct GlobalRecoveryTransitionIntent:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let suiteIdentifier: String
    public let appNamespace: String
    public let estateID: UUID
    public let scopeID: SecretScopeID
    public let challenge: FullLossRecoveryChallenge
    public let warning: FullLossRecoveryWarningAcknowledgement
    public let currentCommitDigest: SecretRecordDigest
    public let currentPolicyDigest: SecretRecordDigest
    public let currentPolicyEpoch: UInt64
    public let currentGenerationID: SecretGenerationID
    public let currentRecoveryRecipient: RecoveryRecipientDescriptor
    public let replacementDeviceID: TrustedDeviceID
    public let replacementCredentialID: DeviceCredentialID
    public let replacementSigningPublicKey: SigningPublicKeyDescriptor
    public let replacementAgreementPublicKey: KeyAgreementPublicKeyDescriptor
    public let signingPossessionProof: Data
    public let agreementPossessionProof: Data
    public let candidatePolicyEpoch: UInt64
    public let candidateGenerationID: SecretGenerationID
    public let candidateSignedPolicyDigest: SecretRecordDigest
    public let replacementRecoveryRecipient: RecoveryRecipientDescriptor
    public let recoveryEnvelopeDigest: SecretRecordDigest
    public let candidateSemantics: FullLossRecoveryCandidateSemantics

    public init(
        suiteIdentifier: String = FullLossRecoveryContract.suiteIdentifier,
        appNamespace: String,
        estateID: UUID,
        scopeID: SecretScopeID,
        challenge: FullLossRecoveryChallenge,
        warning: FullLossRecoveryWarningAcknowledgement,
        currentCommitDigest: SecretRecordDigest,
        currentPolicyDigest: SecretRecordDigest,
        currentPolicyEpoch: UInt64,
        currentGenerationID: SecretGenerationID,
        currentRecoveryRecipient: RecoveryRecipientDescriptor,
        replacementDeviceID: TrustedDeviceID,
        replacementCredentialID: DeviceCredentialID,
        replacementSigningPublicKey: SigningPublicKeyDescriptor,
        replacementAgreementPublicKey: KeyAgreementPublicKeyDescriptor,
        signingPossessionProof: Data,
        agreementPossessionProof: Data,
        candidatePolicyEpoch: UInt64,
        candidateGenerationID: SecretGenerationID,
        candidateSignedPolicyDigest: SecretRecordDigest,
        replacementRecoveryRecipient: RecoveryRecipientDescriptor,
        recoveryEnvelopeDigest: SecretRecordDigest,
        candidateSemantics: FullLossRecoveryCandidateSemantics
    ) throws {
        guard suiteIdentifier == FullLossRecoveryContract.suiteIdentifier else {
            throw FullLossRecoveryContractError.invalidSuite
        }
        guard !appNamespace.isEmpty, appNamespace.count <= 256 else {
            throw FullLossRecoveryContractError.invalidNamespace
        }
        guard
            currentPolicyEpoch < UInt64.max,
            candidatePolicyEpoch == currentPolicyEpoch + 1
        else {
            throw FullLossRecoveryContractError.invalidEpoch
        }
        guard
            replacementSigningPublicKey.keyIdentifier
                != replacementAgreementPublicKey.keyIdentifier,
            replacementSigningPublicKey.publicKeyBytes
                != replacementAgreementPublicKey.publicKeyBytes,
            !signingPossessionProof.isEmpty,
            !agreementPossessionProof.isEmpty,
            candidateSignedPolicyDigest == candidateSemantics.signedPolicyDigest,
            recoveryEnvelopeDigest == candidateSemantics.recoveryEnvelopeDigest
        else {
            throw FullLossRecoveryContractError.invalidPossessionTranscript
        }
        self.suiteIdentifier = suiteIdentifier
        self.appNamespace = appNamespace
        self.estateID = estateID
        self.scopeID = scopeID
        self.challenge = challenge
        self.warning = warning
        self.currentCommitDigest = currentCommitDigest
        self.currentPolicyDigest = currentPolicyDigest
        self.currentPolicyEpoch = currentPolicyEpoch
        self.currentGenerationID = currentGenerationID
        self.currentRecoveryRecipient = currentRecoveryRecipient
        self.replacementDeviceID = replacementDeviceID
        self.replacementCredentialID = replacementCredentialID
        self.replacementSigningPublicKey = replacementSigningPublicKey
        self.replacementAgreementPublicKey = replacementAgreementPublicKey
        self.signingPossessionProof = signingPossessionProof
        self.agreementPossessionProof = agreementPossessionProof
        self.candidatePolicyEpoch = candidatePolicyEpoch
        self.candidateGenerationID = candidateGenerationID
        self.candidateSignedPolicyDigest = candidateSignedPolicyDigest
        self.replacementRecoveryRecipient = replacementRecoveryRecipient
        self.recoveryEnvelopeDigest = recoveryEnvelopeDigest
        self.candidateSemantics = candidateSemantics
    }

    private enum CodingKeys: String, CodingKey {
        case suiteIdentifier, appNamespace, estateID, scopeID, challenge, warning
        case currentCommitDigest, currentPolicyDigest, currentPolicyEpoch
        case currentGenerationID, currentRecoveryRecipient
        case replacementDeviceID, replacementCredentialID
        case replacementSigningPublicKey, replacementAgreementPublicKey
        case signingPossessionProof, agreementPossessionProof
        case candidatePolicyEpoch, candidateGenerationID
        case candidateSignedPolicyDigest, replacementRecoveryRecipient
        case recoveryEnvelopeDigest, candidateSemantics
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            suiteIdentifier: values.decode(
                String.self,
                forKey: .suiteIdentifier
            ),
            appNamespace: values.decode(String.self, forKey: .appNamespace),
            estateID: values.decode(UUID.self, forKey: .estateID),
            scopeID: values.decode(SecretScopeID.self, forKey: .scopeID),
            challenge: values.decode(
                FullLossRecoveryChallenge.self,
                forKey: .challenge
            ),
            warning: values.decode(
                FullLossRecoveryWarningAcknowledgement.self,
                forKey: .warning
            ),
            currentCommitDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .currentCommitDigest
            ),
            currentPolicyDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .currentPolicyDigest
            ),
            currentPolicyEpoch: values.decode(
                UInt64.self,
                forKey: .currentPolicyEpoch
            ),
            currentGenerationID: values.decode(
                SecretGenerationID.self,
                forKey: .currentGenerationID
            ),
            currentRecoveryRecipient: values.decode(
                RecoveryRecipientDescriptor.self,
                forKey: .currentRecoveryRecipient
            ),
            replacementDeviceID: values.decode(
                TrustedDeviceID.self,
                forKey: .replacementDeviceID
            ),
            replacementCredentialID: values.decode(
                DeviceCredentialID.self,
                forKey: .replacementCredentialID
            ),
            replacementSigningPublicKey: values.decode(
                SigningPublicKeyDescriptor.self,
                forKey: .replacementSigningPublicKey
            ),
            replacementAgreementPublicKey: values.decode(
                KeyAgreementPublicKeyDescriptor.self,
                forKey: .replacementAgreementPublicKey
            ),
            signingPossessionProof: values.decode(
                Data.self,
                forKey: .signingPossessionProof
            ),
            agreementPossessionProof: values.decode(
                Data.self,
                forKey: .agreementPossessionProof
            ),
            candidatePolicyEpoch: values.decode(
                UInt64.self,
                forKey: .candidatePolicyEpoch
            ),
            candidateGenerationID: values.decode(
                SecretGenerationID.self,
                forKey: .candidateGenerationID
            ),
            candidateSignedPolicyDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .candidateSignedPolicyDigest
            ),
            replacementRecoveryRecipient: values.decode(
                RecoveryRecipientDescriptor.self,
                forKey: .replacementRecoveryRecipient
            ),
            recoveryEnvelopeDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .recoveryEnvelopeDigest
            ),
            candidateSemantics: values.decode(
                FullLossRecoveryCandidateSemantics.self,
                forKey: .candidateSemantics
            )
        )
    }
}
