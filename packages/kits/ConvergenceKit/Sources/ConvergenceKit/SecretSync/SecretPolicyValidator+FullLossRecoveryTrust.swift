import Foundation

extension SecretPolicyValidator {
    static func validateFullLossRecoveryTrust(
        intent: GlobalRecoveryTransitionIntent,
        currentTrust: [DeviceCredentialID: DeviceTrustRecord],
        candidateTrust: [DeviceCredentialID: DeviceTrustRecord],
        credentialsByID: [DeviceCredentialID: TrustedDeviceCredential],
        commit: SecretTransitionCommit
    ) throws {
        let replacementID = intent.replacementCredentialID
        let newIDs = Set(candidateTrust.keys).subtracting(currentTrust.keys)
        let priorCredentials = credentialsByID.values.filter {
            $0.credentialID != replacementID
        }
        let priorDeviceIDs = Set(priorCredentials.map(\.deviceID))
        let priorKeyIdentifiers = Set(
            priorCredentials.flatMap {
                [
                    $0.signingPublicKey.keyIdentifier,
                    $0.keyAgreementPublicKey.keyIdentifier,
                ]
            }
                + [
                    intent.currentRecoveryRecipient.keyAgreementPublicKey
                        .keyIdentifier,
                    intent.currentRecoveryRecipient
                        .authorizationSigningPublicKey.keyIdentifier,
                ]
        )
        let priorPublicKeyBytes = Set(
            priorCredentials.flatMap {
                [
                    $0.signingPublicKey.publicKeyBytes,
                    $0.keyAgreementPublicKey.publicKeyBytes,
                ]
            }
                + [
                    intent.currentRecoveryRecipient.keyAgreementPublicKey
                        .publicKeyBytes,
                    intent.currentRecoveryRecipient
                        .authorizationSigningPublicKey.publicKeyBytes,
                ]
        )
        let replacementKeyIdentifiers = [
            intent.replacementSigningPublicKey.keyIdentifier,
            intent.replacementAgreementPublicKey.keyIdentifier,
            intent.replacementRecoveryRecipient.keyAgreementPublicKey
                .keyIdentifier,
            intent.replacementRecoveryRecipient.authorizationSigningPublicKey
                .keyIdentifier,
        ]
        let replacementPublicKeyBytes = [
            intent.replacementSigningPublicKey.publicKeyBytes,
            intent.replacementAgreementPublicKey.publicKeyBytes,
            intent.replacementRecoveryRecipient.keyAgreementPublicKey
                .publicKeyBytes,
            intent.replacementRecoveryRecipient.authorizationSigningPublicKey
                .publicKeyBytes,
        ]
        // Every cryptographic role receives independent material. Comparing
        // both identifiers and encoded keys prevents a renamed key from
        // crossing device, agreement, authorization, or recovery roles.
        let replacementKeyIdentifierSet = Set(replacementKeyIdentifiers)
        let replacementPublicKeyByteSet = Set(replacementPublicKeyBytes)
        guard
            newIDs == Set([replacementID]),
            Set(credentialsByID.keys) == Set(candidateTrust.keys),
            let replacement = credentialsByID[replacementID],
            replacement.status == .active,
            replacement.deviceID == intent.replacementDeviceID,
            !priorDeviceIDs.contains(replacement.deviceID),
            replacement.signingPublicKey == intent.replacementSigningPublicKey,
            replacement.keyAgreementPublicKey
                == intent.replacementAgreementPublicKey,
            replacementKeyIdentifierSet.count
                == replacementKeyIdentifiers.count,
            replacementPublicKeyByteSet.count
                == replacementPublicKeyBytes.count,
            priorKeyIdentifiers.isDisjoint(with: replacementKeyIdentifierSet),
            priorPublicKeyBytes.isDisjoint(with: replacementPublicKeyByteSet),
            replacement.enrollmentProof.challengeID
                == intent.challenge.challengeID,
            replacement.enrollmentProof.challengeBytes
                == intent.challenge.nonce,
            replacement.enrollmentProof.signingProofBytes
                == intent.signingPossessionProof,
            replacement.enrollmentProof.keyAgreementProofBytes
                == intent.agreementPossessionProof,
            replacement.enrollmentProof.globalRecoveryAuthority
                == GlobalRecoveryEnrollmentAuthority(
                    requestID: intent.challenge.requestID,
                    recoveryRecipientID: intent.currentRecoveryRecipient
                        .recoveryRecipientID
                ),
            let replacementTrust = candidateTrust[replacementID],
            replacementTrust.trustState == .trusted,
            replacementTrust.effectivePolicyEpoch == commit.policyEpoch,
            currentTrust.keys.allSatisfy({
                candidateTrust[$0]?.trustState == .revoked
            }),
            candidateTrust.values.filter({ $0.trustState == .trusted }).count
                == 1
        else {
            throw SecretPolicyValidationError.fullLossRecoveryTrustMismatch
        }
    }
}
