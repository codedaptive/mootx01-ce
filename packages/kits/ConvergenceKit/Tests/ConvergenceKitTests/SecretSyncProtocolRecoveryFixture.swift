// Shared test setup for SecretSyncProtocolContractTests: the recovery-contract fixture and its recovery checks.
import Foundation
import Testing
@testable import ConvergenceKit

struct RecoveryContractFixture {
    let recipient: RecoveryRecipientDescriptor
    let confirmation: BlindRecoveryConfirmationEvidence
    let enrollment: RecoveryEnrollmentRequest
    let currentGeneration: SecretGenerationID
    let replacementGeneration: SecretGenerationID
    let anchorCommitment: SecretBootstrapFreshnessCommitment
    let rotation: RecoveryRotationRequest
    let breakGlass: BreakGlassRecoveryRequest
    let anchor: FreshnessAnchorFake
    let custody: RecoveryCustodyFake
}

func recoveryContractFixture() throws -> RecoveryContractFixture {
    let recipient = try recoveryRecipient(1)
    let confirmation = try BlindRecoveryConfirmationEvidence(
        recoveryRecipientID: recipient.recoveryRecipientID,
        challengeID: fixtureUUID(61),
        evidenceBytes: Data([0x61])
    )
    let enrollment = try RecoveryEnrollmentRequest(
        requestID: fixtureUUID(62),
        recoveryRecipient: recipient,
        blindConfirmation: confirmation
    )
    let currentGeneration = SecretGenerationID(fixtureUUID(63))
    let replacementGeneration = SecretGenerationID(fixtureUUID(64))
    let commitment = try SecretBootstrapFreshnessCommitment(
        scopeID: SecretScopeID(fixtureUUID(66)),
        latestPolicyEpoch: 9,
        headCommitDigest: digest(0x66),
        policyDigest: digest(0x67)
    )
    let rotation = try RecoveryRotationRequest(
        requestID: fixtureUUID(65),
        scopeID: commitment.scopeID,
        currentRecoveryRecipientID: recipient.recoveryRecipientID,
        replacementRecoveryRecipient: recipient,
        currentGenerationID: currentGeneration,
        replacementGenerationID: replacementGeneration,
        expectedFreshnessCommitment: commitment,
        blindConfirmation: confirmation
    )
    let breakGlass = try BreakGlassRecoveryRequest(
        requestID: fixtureUUID(68),
        scopeID: commitment.scopeID,
        recoveryRecipientID: recipient.recoveryRecipientID,
        sealedGenerationID: replacementGeneration,
        expectedFreshnessCommitment: commitment,
        blindConfirmation: confirmation
    )
    return RecoveryContractFixture(
        recipient: recipient,
        confirmation: confirmation,
        enrollment: enrollment,
        currentGeneration: currentGeneration,
        replacementGeneration: replacementGeneration,
        anchorCommitment: commitment,
        rotation: rotation,
        breakGlass: breakGlass,
        anchor: FreshnessAnchorFake(commitment: commitment),
        custody: RecoveryCustodyFake(recipient: recipient)
    )
}

func expectRecoveryOperations(
    _ fixture: RecoveryContractFixture
) async throws {
    #expect(
        try await fixture.custody.globalRecoveryRecipient()
            == fixture.recipient
    )
    #expect(
        try await fixture.custody.stageEnrollment(fixture.enrollment).requestID
            == fixture.enrollment.requestID
    )
    #expect(
        try await fixture.custody.stageRotation(
            fixture.rotation,
            freshnessAnchor: fixture.anchor
        ).requestID == fixture.rotation.requestID
    )
    #expect(
        try await fixture.custody.stageBreakGlass(
            fixture.breakGlass,
            freshnessAnchor: fixture.anchor
        ).requestID == fixture.breakGlass.requestID
    )
    #expect(fixture.enrollment.recoveryRecipient == fixture.recipient)
}

func expectRecoveryGenerationReuseRejected(
    _ fixture: RecoveryContractFixture
) {
    do {
        _ = try RecoveryRotationRequest(
            requestID: fixtureUUID(67),
            scopeID: fixture.anchorCommitment.scopeID,
            currentRecoveryRecipientID: fixture.recipient.recoveryRecipientID,
            replacementRecoveryRecipient: fixture.recipient,
            currentGenerationID: fixture.currentGeneration,
            replacementGenerationID: fixture.currentGeneration,
            expectedFreshnessCommitment: fixture.anchorCommitment,
            blindConfirmation: fixture.confirmation
        )
        Issue.record("rotation accepted generation reuse")
    } catch let error as SecretSyncInterfaceError {
        #expect(error == .generationReuse)
    } catch {
        Issue.record("unexpected recovery rotation error: \(error)")
    }
}

private func recoveryRecipient(
    _ suffix: Int
) throws -> RecoveryRecipientDescriptor {
    try RecoveryRecipientDescriptor(
        recoveryRecipientID: fixtureUUID(500 + suffix),
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .agreementAlgorithmIdentifier,
            keyIdentifier: Data([UInt8(80 + suffix)]),
            publicKeyBytes: Data([0x04])
                + Data(repeating: UInt8(81 + suffix), count: 64)
        ),
        authorizationSigningPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .authorizationSigningAlgorithmIdentifier,
            keyIdentifier: Data([UInt8(82 + suffix)]),
            publicKeyBytes: Data([0x04])
                + Data(repeating: UInt8(83 + suffix), count: 64)
        )
    )
}

private func fixtureUUID(_ suffix: Int) -> UUID {
    UUID(
        uuidString: String(
            format: "00000000-0000-0000-0000-%012d",
            suffix
        )
    )!
}
