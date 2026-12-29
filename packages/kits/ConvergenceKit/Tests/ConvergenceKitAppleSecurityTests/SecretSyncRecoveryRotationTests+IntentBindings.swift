import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryRotationTests {
  @Test("break-glass intent bindings reject substitution before consumption")
  func breakGlassIntentBindings() async throws {
    for mutation in U6BIntentMutation.allCases {
      let fixture = U6BFixture()
      let custody = fixture.custody()
      let current = try await enroll(custody, fixture: fixture)
      let handle = try await custody.beginBreakGlass(
        requestID: UUID(
          uuidString: "66000000-0000-0000-0000-000000000006"
        )!,
        scopeID: fixture.scopeID,
        currentRecoveryRecipient: current,
        sealedGenerationID: fixture.currentGenerationID,
        expectedFreshnessCommitment: fixture.freshness
      )
      let phrase = try SecretSyncRecoveryMnemonic(
        masterSeed: Data(0..<32)
      ).canonicalPhrase
      // The user confirms this exact intent, and nothing else may be signed.
      let exactIntent = try makeU6BIntent(
        fixture: fixture,
        handle: handle,
        current: current
      )
      let confirmation = try await custody.confirmBreakGlass(
        handle,
        phrase: phrase,
        intent: exactIntent
      )
      let request = try BreakGlassRecoveryRequest(
        requestID: handle.requestID,
        scopeID: fixture.scopeID,
        recoveryRecipientID: current.recoveryRecipientID,
        sealedGenerationID: fixture.currentGenerationID,
        expectedFreshnessCommitment: fixture.freshness,
        blindConfirmation: confirmation
      )
      let alternateDescriptor = try SecretSyncRecoverySeedDerivation().derive(
        masterSeed: Data((1...32).map(UInt8.init)),
        recoveryRecipientID: current.recoveryRecipientID
      ).descriptor
      let changedDigest = try SecretRecordDigest(
        bytes: Data(repeating: 0x99, count: 32)
      )
      let changedIntent: GlobalRecoveryTransitionIntent
      switch mutation {
      case .request:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          challengeRequestID: UUID()
        )
      case .challenge:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          challengeID: UUID()
        )
      case .session:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          sessionID: UUID()
        )
      case .scope:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          scopeID: SecretScopeID(UUID())
        )
      case .generation:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          currentGenerationID: SecretGenerationID(UUID())
        )
      case .descriptor:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          currentRecoveryRecipient: alternateDescriptor
        )
      case .epoch:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          currentPolicyEpoch: fixture.freshness.latestPolicyEpoch + 1
        )
      case .commit:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          currentCommitDigest: changedDigest
        )
      case .policy:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          currentPolicyDigest: changedDigest
        )
      case .appNamespace:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          appNamespace: "com.codedaptive.mootx01.attacker"
        )
      case .estateID:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          estateID: UUID()
        )
      case .replacementDeviceID:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          replacementDeviceID: TrustedDeviceID(UUID())
        )
      case .replacementCredentialID:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          replacementCredentialID: DeviceCredentialID(UUID())
        )
      case .replacementSigningPublicKey:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          replacementSigningPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: "mootx01.test.replacement-signing.v1",
            keyIdentifier: Data(repeating: 0x81, count: 32),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x82, count: 64)
          )
        )
      case .replacementAgreementPublicKey:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          replacementAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "mootx01.test.replacement-agreement.v1",
            keyIdentifier: Data(repeating: 0x91, count: 32),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x92, count: 64)
          )
        )
      case .signingPossessionProof:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          signingPossessionProof: Data([0x7A])
        )
      case .agreementPossessionProof:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          agreementPossessionProof: Data([0x7B])
        )
      case .candidateGenerationID:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          candidateGenerationID: SecretGenerationID(UUID())
        )
      case .replacementRecoveryRecipient:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          replacementRecoveryRecipient: alternateDescriptor
        )
      case .candidateSignedPolicyDigest:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          candidateSignedPolicyDigest: changedDigest
        )
      case .recoveryEnvelopeDigest:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          recoveryEnvelopeDigest: changedDigest
        )
      case .candidateSemantics:
        changedIntent = try makeU6BIntent(
          fixture: fixture, handle: handle, current: current,
          candidateScopeSnapshotDigest: changedDigest
        )
      }
      #expect(changedIntent != exactIntent)
      await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
        _ = try await custody.stageBreakGlassAuthorization(
          request,
          intent: changedIntent,
          freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
        )
      }
      // Rejection is non-consuming: the intent the user actually confirmed
      // still signs, and the signature verifies against the current recovery
      // authorization key over exactly those bytes.
      let evidence = try await custody.stageBreakGlassAuthorization(
        request,
        intent: exactIntent,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
      #expect(evidence.intent == exactIntent)
      let publicKey = try P256.Signing.PublicKey(
        x963Representation: current.authorizationSigningPublicKey.publicKeyBytes
      )
      #expect(
        publicKey.isValidSignature(
          try P256.Signing.ECDSASignature(
            rawRepresentation: evidence.signature
          ),
          for: try exactIntent.canonicalBytes()
        )
      )
      #expect(
        !publicKey.isValidSignature(
          try P256.Signing.ECDSASignature(
            rawRepresentation: evidence.signature
          ),
          for: try changedIntent.canonicalBytes()
        )
      )
    }
  }

  @Test("the warning acknowledgement is not a substitutable field")
  func warningAcknowledgementIsNotSubstitutable() throws {
    // `warning` is listed as substitution-sensitive, but all three of its
    // components are pinned by the contract, so a substituted warning is not
    // constructible in the first place — there is no mutated intent for the
    // digest to reject. This records that fact where the other substitution
    // cases live, so its absence from `U6BIntentMutation` reads as covered
    // rather than missed.
    #expect(throws: FullLossRecoveryContractError.invalidWarningAcknowledgement) {
      _ = try FullLossRecoveryWarningAcknowledgement(
        acknowledgement: "acknowledged-nothing-at-all"
      )
    }
    #expect(throws: FullLossRecoveryContractError.invalidWarningAcknowledgement) {
      _ = try FullLossRecoveryWarningAcknowledgement(
        semanticIdentifier: "mootx01.attacker.warning",
        acknowledgement: "acknowledged-no-erasure-and-rollback-risk"
      )
    }
    #expect(throws: FullLossRecoveryContractError.invalidWarningAcknowledgement) {
      _ = try FullLossRecoveryWarningAcknowledgement(
        version: 0xFFFF,
        acknowledgement: "acknowledged-no-erasure-and-rollback-risk"
      )
    }
  }
}
