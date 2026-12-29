import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryRotationTests {
  @Test("protocol break-glass evidence is unsigned custody material")
  func breakGlassCustodyEvidence() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let phrase = try SecretSyncRecoveryMnemonic(masterSeed: Data(0..<32)).canonicalPhrase
    let handle = try await custody.beginBreakGlass(
      requestID: UUID(uuidString: "60000000-0000-0000-0000-000000000006")!,
      scopeID: fixture.scopeID,
      currentRecoveryRecipient: current,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    // The pre-confirmation transcript: what `beginBreakGlass` commits to,
    // before any intent exists to bind. Its framing is unchanged, so the
    // frozen length and digest still hold.
    let breakGlassBranch = SecretSyncRecoveryBranch.breakGlass(
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: current.recoveryRecipientID,
      sealedGenerationID: fixture.currentGenerationID,
      freshness: fixture.freshness,
      intentDigest: nil
    )
    let transcript = try SecretSyncRecoveryKeyCustody.transcript(
      handle: handle,
      branch: breakGlassBranch,
      descriptor: current
    )
    #expect(transcript.count == 794)
    #expect(
      Data(SHA256.hash(data: transcript))
        == u6Hex("eec3b1352c7d17d4b60da2858b86d863d7a84eb674e9cd48498513934c87019d")
    )
    let intent = try makeU6BIntent(
      fixture: fixture,
      handle: handle,
      current: current
    )
    let intentDigest = Data(SHA256.hash(data: try intent.canonicalBytes()))
    // The bound transcript adds tag 13: two bytes of tag, four of length, and
    // the 32-byte digest. A bound confirmation and an unbound one are
    // therefore different transcripts, which is what stops either standing in
    // for the other.
    let boundTranscript = try SecretSyncRecoveryKeyCustody.transcript(
      handle: handle,
      branch: SecretSyncRecoveryBranch.breakGlass(
        scopeID: fixture.scopeID,
        currentRecoveryRecipientID: current.recoveryRecipientID,
        sealedGenerationID: fixture.currentGenerationID,
        freshness: fixture.freshness,
        intentDigest: intentDigest
      ),
      descriptor: current
    )
    #expect(boundTranscript.count == transcript.count + 38)
    #expect(boundTranscript.count == 832)
    #expect(boundTranscript != transcript)
    #expect(boundTranscript.suffix(32) == intentDigest)
    let confirmation = try await custody.confirmBreakGlass(
      handle,
      phrase: phrase,
      intent: intent
    )
    let request = try BreakGlassRecoveryRequest(
      requestID: handle.requestID,
      scopeID: fixture.scopeID,
      recoveryRecipientID: current.recoveryRecipientID,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: confirmation
    )
    let output = try await custody.stageBreakGlass(
      request,
      freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
    )
    let outputFields = try SecretSyncRecoveryFrame.decode(output.evidenceBytes)
    #expect(outputFields.map(\.tag) == [1, 2, 3, 4, 5])
    #expect(try await custody.globalRecoveryRecipient() == current)
  }

  @Test("explicit break-glass signs only the exact U6A intent")
  func breakGlassAuthorization() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let phrase = try SecretSyncRecoveryMnemonic(
      masterSeed: Data(0..<32)
    ).canonicalPhrase
    let handle = try await custody.beginBreakGlass(
      requestID: UUID(uuidString: "61000000-0000-0000-0000-000000000006")!,
      scopeID: fixture.scopeID,
      currentRecoveryRecipient: current,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let intent = try makeU6BIntent(
      fixture: fixture,
      handle: handle,
      current: current
    )
    let confirmation = try await custody.confirmBreakGlass(
      handle,
      phrase: phrase,
      intent: intent
    )
    let request = try BreakGlassRecoveryRequest(
      requestID: handle.requestID,
      scopeID: fixture.scopeID,
      recoveryRecipientID: current.recoveryRecipientID,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: confirmation
    )
    let evidence = try await custody.stageBreakGlassAuthorization(
      request,
      intent: intent,
      freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
    )

    #expect(evidence.intent == intent)
    #expect(evidence.signature.count == 64)
    let signature = try P256.Signing.ECDSASignature(
      rawRepresentation: evidence.signature
    )
    let publicKey = try P256.Signing.PublicKey(
      x963Representation: current.authorizationSigningPublicKey.publicKeyBytes
    )
    #expect(
      publicKey.isValidSignature(
        signature,
        for: try intent.canonicalBytes()
      )
    )
    let alteredIntent = try makeU6BIntent(
      fixture: fixture,
      handle: handle,
      current: current,
      estateID: UUID(
        uuidString: "63000000-0000-0000-0000-000000000007"
      )!
    )
    #expect(
      !publicKey.isValidSignature(
        signature,
        for: try alteredIntent.canonicalBytes()
      )
    )
    let authorization = try FullLossRecoveryAuthorization(
      recordDigest: SecretRecordDigest(bytes: Data(repeating: 0xee, count: 32)),
      intent: evidence.intent,
      signature: evidence.signature
    )
    #expect(try authorization.signingBytes() == intent.canonicalBytes())
  }
}
