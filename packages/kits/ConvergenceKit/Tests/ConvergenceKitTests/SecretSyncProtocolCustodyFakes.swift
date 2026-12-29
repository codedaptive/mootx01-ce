// Shared test setup for SecretSyncProtocolContractTests: the signing, agreement and recovery custody fakes.
import Foundation
@testable import ConvergenceKit

actor SigningCustodyFake:
    SecretSyncSigningPublicCredentialRetrieving,
    SecretSyncSigningKeyCustody
{
    let credentialID: DeviceCredentialID
    let handle: SigningPrivateKeyHandle
    let publicKey: SigningPublicKeyDescriptor

    init(
        credentialID: DeviceCredentialID,
        handle: SigningPrivateKeyHandle,
        publicKey: SigningPublicKeyDescriptor
    ) {
        self.credentialID = credentialID
        self.handle = handle
        self.publicKey = publicKey
    }

    func signingPublicCredential(
        for credentialID: DeviceCredentialID
    ) async throws -> SigningPublicKeyDescriptor {
        precondition(credentialID == self.credentialID)
        return publicKey
    }

    func signingPrivateKeyHandle(
        for credentialID: DeviceCredentialID
    ) async throws -> SigningPrivateKeyHandle {
        precondition(credentialID == self.credentialID)
        return handle
    }

    func proveSigningKeyPossession(
        _ request: SigningProofOfPossessionRequest
    ) async throws -> SigningProofOfPossessionResult {
        precondition(request.privateKeyHandle == handle)
        return try SigningProofOfPossessionResult(
            credentialID: request.credentialID,
            challengeID: request.challengeID,
            proofBytes: Data([0xB1])
        )
    }
}

actor AgreementCustodyFake:
    SecretSyncKeyAgreementPublicCredentialRetrieving,
    SecretSyncKeyAgreementKeyCustody
{
    let credentialID: DeviceCredentialID
    let handle: KeyAgreementPrivateKeyHandle
    let publicKey: KeyAgreementPublicKeyDescriptor

    init(
        credentialID: DeviceCredentialID,
        handle: KeyAgreementPrivateKeyHandle,
        publicKey: KeyAgreementPublicKeyDescriptor
    ) {
        self.credentialID = credentialID
        self.handle = handle
        self.publicKey = publicKey
    }

    func keyAgreementPublicCredential(
        for credentialID: DeviceCredentialID
    ) async throws -> KeyAgreementPublicKeyDescriptor {
        precondition(credentialID == self.credentialID)
        return publicKey
    }

    func keyAgreementPrivateKeyHandle(
        for credentialID: DeviceCredentialID
    ) async throws -> KeyAgreementPrivateKeyHandle {
        precondition(credentialID == self.credentialID)
        return handle
    }

    func proveKeyAgreementKeyPossession(
        _ request: KeyAgreementProofOfPossessionRequest
    ) async throws -> KeyAgreementProofOfPossessionResult {
        precondition(request.privateKeyHandle == handle)
        return try KeyAgreementProofOfPossessionResult(
            credentialID: request.credentialID,
            challengeID: request.challengeID,
            proofBytes: Data([0xB2])
        )
    }
}

actor RecoveryCustodyFake: SecretSyncRecoveryRecipientCustody {
    let recipient: RecoveryRecipientDescriptor

    init(recipient: RecoveryRecipientDescriptor) {
        self.recipient = recipient
    }

    func globalRecoveryRecipient() async throws -> RecoveryRecipientDescriptor? {
        recipient
    }

    func stageEnrollment(
        _ request: RecoveryEnrollmentRequest
    ) async throws -> RecoveryOperationEvidence {
        return try RecoveryOperationEvidence(
            requestID: request.requestID,
            evidenceBytes: Data([0xE1])
        )
    }

    func stageRotation(
        _ request: RecoveryRotationRequest,
        freshnessAnchor: any ExternalBootstrapFreshnessAnchor
    ) async throws -> RecoveryOperationEvidence {
        let commitment = try await freshnessAnchor.latestCommitment(
            for: request.scopeID
        )
        precondition(commitment == request.expectedFreshnessCommitment)
        return try RecoveryOperationEvidence(
            requestID: request.requestID,
            evidenceBytes: Data([0xE2])
        )
    }

    func stageBreakGlass(
        _ request: BreakGlassRecoveryRequest,
        freshnessAnchor: any ExternalBootstrapFreshnessAnchor
    ) async throws -> RecoveryOperationEvidence {
        let commitment = try await freshnessAnchor.latestCommitment(
            for: request.scopeID
        )
        precondition(commitment == request.expectedFreshnessCommitment)
        return try RecoveryOperationEvidence(
            requestID: request.requestID,
            evidenceBytes: Data([0xE3])
        )
    }
}
