import ConvergenceKit
import Foundation
import Testing

@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

extension SecretSyncCustodyContractTests {
  @Test(
    "opt-in supported-hardware custody and user-presence proof",
    .enabled(if: ProcessInfo.processInfo.environment["MOOT_KEYCHAIN_TESTS"] == "1")
  )
  func supportedHardwareProof() async throws {
    guard SecretSyncSecureEnclaveCustody.hardwareAvailable else {
      throw SecretSyncCustodyError.hardwareUnavailable
    }

    // The strict cleanup below deletes both test-service role items and proves
    // them absent before clearing the checkpoint.
    let service = "ai.mootx01.test." + UUID().uuidString.lowercased()
    let provider = makeSecretSyncHardwareCustodyForCLITest(serviceOverride: service)
    let checkpointDirectory = FileManager.default.temporaryDirectory
      .appendingPathComponent("u7-custody-checkpoint-\(UUID().uuidString)")
    // Custody hands the generation to the checkpoint before it persists either
    // role record, so the recorded generation names every credential that can
    // persist, including one a failed creation or rollback left.
    let checkpointed = HardwareCheckpointRecorder()

    // Cleanup failure takes precedence over a proof failure. The checkpoint is
    // cleared only after both exact test-service roles are independently absent, so
    // a failed cleanup leaves it naming the credential still to remove.
    func removeProofCredential() async throws {
      // With no generation recorded the checkpoint closure never ran, so custody
      // persisted nothing and no checkpoint was written.
      guard let generation = await checkpointed.generation else { return }
      do {
        try await provider.removeCredentialForPhysicalProof(
          generation.credentialID
        )
        guard try hardwareCredentialIsAbsent(generation, serviceOverride: service) else {
          throw SecretSyncCustodyError.cryptographicFailure
        }
        // A checkpoint write that failed before creating its directory left
        // nothing on disk to clear.
        if FileManager.default.fileExists(atPath: checkpointDirectory.path) {
          try FileManager.default.removeItem(at: checkpointDirectory)
        }
      } catch let cleanupError as SecretSyncCustodyError {
        throw cleanupError
      } catch {
        throw SecretSyncCustodyError.cryptographicFailure
      }
    }

    // Every exit from here runs removeProofCredential() once: the catch runs it
    // before rethrowing a creation or proof failure, and the success path runs
    // it after the do. A deferred block cannot throw, so it could not report a
    // cleanup failure ahead of the failure it follows; this proof uses none.
    do {
      let generation = try await provider.createCredential(
        for: TrustedDeviceID(UUID()),
        checkpointBeforePersistence: { generation in
          await checkpointed.record(generation)
          try writeDurableHardwareCheckpoint(
            generation, directory: checkpointDirectory
          )
        }
      )
      do {
        // A new provider owns new LA contexts and reloads the opaque handles
        // from the Data Protection Keychain rather than retaining key objects.
        let reloaded = makeSecretSyncHardwareCustodyForCLITest(serviceOverride: service)
        let signingHandle = try await reloaded.signingPrivateKeyHandle(
          for: generation.credentialID
        )
        let agreementHandle = try await reloaded.keyAgreementPrivateKeyHandle(
          for: generation.credentialID
        )
        guard
          signingHandle == generation.signingHandle,
          agreementHandle == generation.agreementHandle,
          try hardwareAttributesAreLocked(generation, serviceOverride: service)
        else {
          throw SecretSyncCustodyError.cryptographicFailure
        }

        let now = Date()
        let transcript = try SecretSyncProofOfPossessionTranscript(
          challengeID: UUID(),
          sessionID: UUID(),
          issuedAt: now.addingTimeInterval(-1),
          expiresAt: now.addingTimeInterval(300),
          deviceID: generation.deviceID,
          credentialID: generation.credentialID,
          signingPublicKey: generation.signingPublicKey,
          agreementPublicKey: generation.agreementPublicKey,
          authorityCredentialID: DeviceCredentialID(UUID()),
          freshnessCommitment: try SecretBootstrapFreshnessCommitment(
            scopeID: SecretScopeID(UUID()),
            latestPolicyEpoch: 1,
            headCommitDigest: hardwareDigest(0x31),
            policyDigest: hardwareDigest(0x32)
          )
        )
        let signingChallenge = try SecretSyncSigningProofChallenge(
          transcript: transcript
        )
        let agreement = try SecretSyncAgreementProofChallenge.create(
          transcript: transcript
        )
        let signingProof = try await reloaded.proveSigningKeyPossession(
          SigningProofOfPossessionRequest(
            credentialID: generation.credentialID,
            privateKeyHandle: signingHandle,
            challengeID: transcript.challengeID,
            challengeBytes: signingChallenge.canonicalBytes
          )
        )
        let agreementProof = try await reloaded.proveKeyAgreementKeyPossession(
          KeyAgreementProofOfPossessionRequest(
            credentialID: generation.credentialID,
            privateKeyHandle: agreementHandle,
            challengeID: transcript.challengeID,
            challengeBytes: agreement.challenge.canonicalBytes
          )
        )
        let crossRoleProofAccepted: Bool
        do {
          crossRoleProofAccepted = try agreement.verifier.verify(
            signingProof.proofBytes,
            challenge: agreement.challenge,
            candidatePublicKey: generation.agreementPublicKey
          )
        } catch {
          crossRoleProofAccepted = false
        }
        guard
          try SecretSyncProofOfPossession.verifySigning(
            signingProof.proofBytes,
            challengeBytes: signingChallenge.canonicalBytes,
            publicKey: generation.signingPublicKey
          ),
          try agreement.verifier.verify(
            agreementProof.proofBytes,
            challenge: agreement.challenge,
            candidatePublicKey: generation.agreementPublicKey
          ),
          !crossRoleProofAccepted
        else {
          throw SecretSyncCustodyError.invalidProof
        }

        let changedHead = try SecretBootstrapFreshnessCommitment(
          scopeID: transcript.freshnessCommitment.scopeID,
          latestPolicyEpoch: transcript.freshnessCommitment.latestPolicyEpoch,
          headCommitDigest: hardwareDigest(0x41),
          policyDigest: transcript.freshnessCommitment.policyDigest
        )
        let changedChallenge = try SecretSyncSigningProofChallenge(
          transcript: transcript.replacing(
            freshnessCommitment: changedHead
          )
        )
        guard
          !(try SecretSyncProofOfPossession.verifySigning(
            signingProof.proofBytes,
            challengeBytes: changedChallenge.canonicalBytes,
            publicKey: generation.signingPublicKey
          ))
        else {
          throw SecretSyncCustodyError.invalidProof
        }

        let background = SecretSyncLocalAuthorization()
        do {
          _ = try await background.context(for: .background)
          throw SecretSyncCustodyError.backgroundOperationDenied
        } catch SecretSyncCustodyError.backgroundOperationDenied {
          // Expected: the denial occurs before any Keychain/private operation.
        }
      } catch let error as SecretSyncCustodyError {
        throw error
      } catch {
        throw SecretSyncCustodyError.cryptographicFailure
      }
    } catch {
      try await removeProofCredential()
      throw error
    }
    try await removeProofCredential()
  }
}

private func hardwareDigest(_ byte: UInt8) throws -> SecretRecordDigest {
  try SecretRecordDigest(bytes: Data(repeating: byte, count: 32))
}
