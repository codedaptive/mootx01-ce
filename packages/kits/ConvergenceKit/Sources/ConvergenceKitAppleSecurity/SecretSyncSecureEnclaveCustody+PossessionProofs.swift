import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncSecureEnclaveCustody {
  /// Produces a canonical low-S signing proof for a complete bound challenge.
  public func proveSigningKeyPossession(
    _ request: SigningProofOfPossessionRequest
  ) async throws -> SigningProofOfPossessionResult {
    let context = try await authorization.authorityContext()
    do {
      // Load both role descriptors under one fresh authority context because
      // the challenge binds the credential pair, not only the signing key.
      let signingRecord = try await handleStore.record(
        for: request.credentialID,
        role: .signing
      )
      let agreementRecord = try await handleStore.record(
        for: request.credentialID,
        role: .agreement
      )
      guard
        signingRecord.handleID == request.privateKeyHandle.rawValue,
        try SecretSyncProofOfPossession.validateSigningChallenge(
          request.challengeBytes,
          credentialID: request.credentialID,
          signingPublicKey: Self.signingDescriptor(signingRecord),
          agreementPublicKey: Self.agreementDescriptor(agreementRecord),
          challengeID: request.challengeID,
          now: Date()
        ),
        let rawContext = context.localAuthenticationContext
      else {
        throw SecretSyncCustodyError.invalidProof
      }
      let key: SecureEnclave.P256.Signing.PrivateKey
      do {
        key = try SecureEnclave.P256.Signing.PrivateKey(
          dataRepresentation: signingRecord.opaqueKeyRepresentation,
          authenticationContext: rawContext
        )
      } catch {
        throw SecretSyncCustodyError.corruptHandle
      }
      let proof: Data
      do {
        proof = try SecretSyncProofOfPossession.canonicalRawSignature(
          key.signature(for: request.challengeBytes)
        )
      } catch let error as SecretSyncCustodyError {
        throw error
      } catch {
        throw SecretSyncCustodyError.cryptographicFailure
      }
      let result = try SigningProofOfPossessionResult(
        credentialID: request.credentialID,
        challengeID: request.challengeID,
        proofBytes: proof
      )
      await authorization.invalidate(context)
      return result
    } catch let error as SecretSyncCustodyError {
      await authorization.invalidate(context)
      throw error
    } catch {
      await authorization.invalidate(context)
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  /// Produces an externally verifiable agreement proof for a bound challenge.
  public func proveKeyAgreementKeyPossession(
    _ request: KeyAgreementProofOfPossessionRequest
  ) async throws -> KeyAgreementProofOfPossessionResult {
    let context = try await authorization.authorityContext()
    do {
      // Load both role descriptors before key reconstruction so validation
      // binds the agreement response to the complete enrolled credential.
      let signingRecord = try await handleStore.record(
        for: request.credentialID,
        role: .signing
      )
      let agreementRecord = try await handleStore.record(
        for: request.credentialID,
        role: .agreement
      )
      guard
        agreementRecord.handleID == request.privateKeyHandle.rawValue,
        try SecretSyncProofOfPossession.validateAgreementChallenge(
          request.challengeBytes,
          credentialID: request.credentialID,
          signingPublicKey: Self.signingDescriptor(signingRecord),
          agreementPublicKey: Self.agreementDescriptor(agreementRecord),
          challengeID: request.challengeID,
          now: Date()
        ),
        let rawContext = context.localAuthenticationContext
      else {
        throw SecretSyncCustodyError.invalidProof
      }
      let key: SecureEnclave.P256.KeyAgreement.PrivateKey
      do {
        key = try SecureEnclave.P256.KeyAgreement.PrivateKey(
          dataRepresentation: agreementRecord.opaqueKeyRepresentation,
          authenticationContext: rawContext
        )
      } catch {
        throw SecretSyncCustodyError.corruptHandle
      }
      let proof = try SecretSyncProofOfPossession.agreementResponse(
        challengeBytes: request.challengeBytes,
        privateKey: key
      )
      let result = try KeyAgreementProofOfPossessionResult(
        credentialID: request.credentialID,
        challengeID: request.challengeID,
        proofBytes: proof
      )
      await authorization.invalidate(context)
      return result
    } catch let error as SecretSyncCustodyError {
      await authorization.invalidate(context)
      throw error
    } catch {
      await authorization.invalidate(context)
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }
}
