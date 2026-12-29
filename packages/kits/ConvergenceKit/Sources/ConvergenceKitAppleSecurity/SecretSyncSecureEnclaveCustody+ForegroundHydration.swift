import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncSecureEnclaveCustody {
  /// Starts one reusable foreground-only hydration authorization.
  public func beginForegroundHydrationSession()
    async throws -> SecretSyncForegroundAuthorizationSession
  {
    try await authorization.beginForegroundSession()
  }

  /// Opens a routine HPKE envelope inside custody for one foreground session.
  public func openRecipientGenerationKey(
    _ wrappedKeyBytes: Data,
    privateKeyHandle: KeyAgreementPrivateKeyHandle,
    credentialID: DeviceCredentialID,
    context envelopeContext: SecretSyncRecipientEnvelopeContext,
    session: SecretSyncForegroundAuthorizationSession
  ) async throws -> SecretSyncGenerationKey {
    guard envelopeContext.recipientCredentialID == credentialID else {
      // Reject cross-credential relabeling before authorization, Keychain, or
      // Secure Enclave work can reveal anything about the supplied handle.
      throw SecretSyncCustodyError.invalidProof
    }
    _ = try await session.authorizedContext()
    let record = try await handleStore.record(
      for: credentialID,
      role: .agreement
    )
    guard record.handleID == privateKeyHandle.rawValue else {
      throw SecretSyncCustodyError.corruptHandle
    }
    let authorizedContext = try await session.authorizedContext()
    guard let rawContext = authorizedContext.localAuthenticationContext else {
      throw SecretSyncCustodyError.authorizationFailed
    }
    // Revalidate foreground state immediately before each private-key phase;
    // retaining an authorized LAContext alone never grants background use.
    let key: SecureEnclave.P256.KeyAgreement.PrivateKey
    do {
      key = try SecureEnclave.P256.KeyAgreement.PrivateKey(
        dataRepresentation: record.opaqueKeyRepresentation,
        authenticationContext: rawContext
      )
    } catch {
      throw SecretSyncCustodyError.corruptHandle
    }
    let binding: Data
    do {
      binding = try SecretSyncV1Binding.recipientBytes(
        context: envelopeContext
      )
    } catch {
      throw SecretSyncCustodyError.cryptographicFailure
    }
    guard wrappedKeyBytes.count == 113, wrappedKeyBytes.first == 0x04 else {
      throw SecretSyncCustodyError.cryptographicFailure
    }
    let encapsulatedKey = Data(wrappedKeyBytes.prefix(65))
    let ciphertext = Data(wrappedKeyBytes.dropFirst(65))
    _ = try await session.authorizedContext()
    do {
      var recipient = try HPKE.Recipient(
        privateKey: key,
        ciphersuite: .P256_SHA256_AES_GCM_256,
        info: binding,
        encapsulatedKey: encapsulatedKey
      )
      let opened = try recipient.open(
        ciphertext,
        authenticating: binding
      )
      return try SecretSyncGenerationKey(openedBytes: opened)
    } catch {
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }
}
