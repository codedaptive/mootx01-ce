import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

func makeU6BIntent(
  fixture: U6BFixture,
  handle: SecretSyncRecoveryConfirmationHandle,
  current: RecoveryRecipientDescriptor,
  estateID: UUID = UUID(
    uuidString: "63000000-0000-0000-0000-000000000006"
  )!,
  appNamespace: String = "com.codedaptive.mootx01.fulcrum",
  challengeRequestID: UUID? = nil,
  challengeID: UUID? = nil,
  sessionID: UUID? = nil,
  scopeID: SecretScopeID? = nil,
  currentGenerationID: SecretGenerationID? = nil,
  currentRecoveryRecipient: RecoveryRecipientDescriptor? = nil,
  currentPolicyEpoch: UInt64? = nil,
  currentCommitDigest: SecretRecordDigest? = nil,
  currentPolicyDigest: SecretRecordDigest? = nil,
  replacementDeviceID: TrustedDeviceID? = nil,
  replacementCredentialID: DeviceCredentialID? = nil,
  replacementSigningPublicKey: SigningPublicKeyDescriptor? = nil,
  replacementAgreementPublicKey: KeyAgreementPublicKeyDescriptor? = nil,
  signingPossessionProof: Data? = nil,
  agreementPossessionProof: Data? = nil,
  candidateGenerationID: SecretGenerationID? = nil,
  replacementRecoveryRecipient: RecoveryRecipientDescriptor? = nil,
  // The contract ties `candidateSignedPolicyDigest` and
  // `recoveryEnvelopeDigest` to the matching fields of `candidateSemantics`
  // (GlobalRecoveryTransitionIntent.swift:81-82), so each of these
  // moves the semantics block with it. `scopeSnapshotDigest` is the semantics
  // field no top-level field mirrors, so it varies the semantics alone.
  candidateSignedPolicyDigest: SecretRecordDigest? = nil,
  recoveryEnvelopeDigest: SecretRecordDigest? = nil,
  candidateScopeSnapshotDigest: SecretRecordDigest? = nil
) throws -> GlobalRecoveryTransitionIntent {
  let digest: (UInt8) throws -> SecretRecordDigest = {
    try SecretRecordDigest(bytes: Data(repeating: $0, count: 32))
  }
  let candidateSignedPolicy = try candidateSignedPolicyDigest ?? digest(0x31)
  let recoveryEnvelope = try recoveryEnvelopeDigest ?? digest(0x32)
  let semantics = try FullLossRecoveryCandidateSemantics(
    scopeSnapshotDigest: candidateScopeSnapshotDigest ?? digest(0x30),
    signedPolicyDigest: candidateSignedPolicy,
    sealedPayloadDigest: digest(0x33),
    recipientEnvelopeDigests: [digest(0x34)],
    recoveryEnvelopeDigest: recoveryEnvelope,
    purgeRequirementDigests: [digest(0x35)],
    purgeReceiptDigests: [],
    credentialDigests: [digest(0x36)],
    trustRecordDigests: [digest(0x37)]
  )
  let replacement = try SecretSyncRecoverySeedDerivation().derive(
    masterSeed: Data((1...32).map(UInt8.init)),
    recoveryRecipientID: UUID(
      uuidString: "62000000-0000-0000-0000-000000000006"
    )!
  ).descriptor
  let replacementSigning = try replacementSigningPublicKey
    ?? SigningPublicKeyDescriptor(
      algorithmIdentifier: "mootx01.test.replacement-signing.v1",
      keyIdentifier: Data(repeating: 0x41, count: 32),
      publicKeyBytes: Data([0x04]) + Data(repeating: 0x42, count: 64)
    )
  let replacementAgreement = try replacementAgreementPublicKey
    ?? KeyAgreementPublicKeyDescriptor(
      algorithmIdentifier: "mootx01.test.replacement-agreement.v1",
      keyIdentifier: Data(repeating: 0x51, count: 32),
      publicKeyBytes: Data([0x04]) + Data(repeating: 0x52, count: 64)
    )
  return try GlobalRecoveryTransitionIntent(
    appNamespace: appNamespace,
    estateID: estateID,
    scopeID: scopeID ?? fixture.scopeID,
    challenge: FullLossRecoveryChallenge(
      requestID: challengeRequestID ?? handle.requestID,
      challengeID: challengeID ?? handle.challengeID,
      sessionID: sessionID ?? handle.sessionID,
      nonce: Data(repeating: 0x61, count: 16),
      issuedAtMilliseconds: 10_000,
      expiresAtMilliseconds: 20_000
    ),
    warning: FullLossRecoveryWarningAcknowledgement(
      acknowledgement: "acknowledged-no-erasure-and-rollback-risk"
    ),
    currentCommitDigest:
      currentCommitDigest ?? fixture.freshness.headCommitDigest,
    currentPolicyDigest:
      currentPolicyDigest ?? fixture.freshness.policyDigest,
    currentPolicyEpoch:
      currentPolicyEpoch ?? fixture.freshness.latestPolicyEpoch,
    currentGenerationID: currentGenerationID ?? fixture.currentGenerationID,
    currentRecoveryRecipient: currentRecoveryRecipient ?? current,
    replacementDeviceID: replacementDeviceID ?? TrustedDeviceID(
      UUID(uuidString: "64000000-0000-0000-0000-000000000006")!
    ),
    replacementCredentialID: replacementCredentialID ?? DeviceCredentialID(
      UUID(uuidString: "65000000-0000-0000-0000-000000000006")!
    ),
    replacementSigningPublicKey: replacementSigning,
    replacementAgreementPublicKey: replacementAgreement,
    signingPossessionProof: signingPossessionProof ?? Data([0x71]),
    agreementPossessionProof: agreementPossessionProof ?? Data([0x72]),
    candidatePolicyEpoch:
      (currentPolicyEpoch ?? fixture.freshness.latestPolicyEpoch) + 1,
    candidateGenerationID:
      candidateGenerationID ?? fixture.replacementGenerationID,
    candidateSignedPolicyDigest: candidateSignedPolicy,
    replacementRecoveryRecipient: replacementRecoveryRecipient ?? replacement,
    recoveryEnvelopeDigest: recoveryEnvelope,
    candidateSemantics: semantics
  )
}
