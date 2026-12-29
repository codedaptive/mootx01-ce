import ConvergenceKit
import CryptoKit
import Foundation
import Security

/// Production Secure Enclave custody for SecretSync signing and agreement.
public actor SecretSyncSecureEnclaveCustody:
  SecretSyncSigningPublicCredentialRetrieving,
  SecretSyncKeyAgreementPublicCredentialRetrieving,
  SecretSyncSigningKeyCustody,
  SecretSyncKeyAgreementKeyCustody
{
  let handleStore: SecretSyncKeychainHandleStore
  let authorization: SecretSyncLocalAuthorization

  /// Creates production custody in the default application Keychain group.
  public init() {
    handleStore = SecretSyncKeychainHandleStore()
    authorization = SecretSyncLocalAuthorization()
  }

  init(
    handleStore: SecretSyncKeychainHandleStore,
    authorization: SecretSyncLocalAuthorization
  ) {
    self.handleStore = handleStore
    self.authorization = authorization
  }

  /// Reports whether this process can reach a Secure Enclave.
  public nonisolated static var hardwareAvailable: Bool {
    SecureEnclave.isAvailable
  }

  /// Creates two independent Secure Enclave keys for a fresh credential ID.
  ///
  /// `checkpointBeforePersistence` receives only the public generation. Its
  /// successful return must mean the caller crossed its own durable storage
  /// barrier; custody does not persist either opaque key record before then.
  public func createCredential(
    for deviceID: TrustedDeviceID,
    checkpointBeforePersistence: @escaping @Sendable (
      SecretSyncCustodyCredentialGeneration
    ) async throws -> Void
  ) async throws -> SecretSyncCustodyCredentialGeneration {
    guard SecureEnclave.isAvailable else {
      throw SecretSyncCustodyError.hardwareUnavailable
    }
    let context = try await authorization.authorityContext()
    do {
      // Keep creation as one authority-scoped transaction: two independent
      // role keys and both opaque handles must either persist together or both
      // role records are deleted before the method returns.
      let accessControl = try Self.privateKeyAccessControl()
      guard let rawContext = context.localAuthenticationContext else {
        throw SecretSyncCustodyError.authorizationFailed
      }
      let signing: SecureEnclave.P256.Signing.PrivateKey
      let agreement: SecureEnclave.P256.KeyAgreement.PrivateKey
      do {
        signing = try SecureEnclave.P256.Signing.PrivateKey(
          accessControl: accessControl,
          authenticationContext: rawContext
        )
        agreement = try SecureEnclave.P256.KeyAgreement.PrivateKey(
          accessControl: accessControl,
          authenticationContext: rawContext
        )
      } catch {
        throw SecretSyncCustodyError.cryptographicFailure
      }

      let credentialID = DeviceCredentialID(UUID())
      let signingHandle = SigningPrivateKeyHandle(UUID())
      let agreementHandle = KeyAgreementPrivateKeyHandle(UUID())
      let signingRecord = SecretSyncStoredKeyRecord(
        credentialID: credentialID,
        handleID: signingHandle.rawValue,
        role: .signing,
        opaqueKeyRepresentation: signing.dataRepresentation,
        publicKeyBytes: signing.publicKey.x963Representation
      )
      let agreementRecord = SecretSyncStoredKeyRecord(
        credentialID: credentialID,
        handleID: agreementHandle.rawValue,
        role: .agreement,
        opaqueKeyRepresentation: agreement.dataRepresentation,
        publicKeyBytes: agreement.publicKey.x963Representation
      )
      let generation = try Self.generation(
        deviceID: deviceID,
        credentialID: credentialID,
        signingRecord: signingRecord,
        agreementRecord: agreementRecord
      )
      let persisted = try await Self.persistCredentialGeneration(
        generation,
        signingRecord: signingRecord,
        agreementRecord: agreementRecord,
        checkpointBeforePersistence: checkpointBeforePersistence,
        insert: { record in
          try await self.handleStore.insert(record)
        },
        remove: { credentialID, role in
          try await self.handleStore.removeStrict(
            credentialID: credentialID,
            role: role
          )
        }
      )
      await authorization.invalidate(context)
      return persisted
    } catch let error as SecretSyncCustodyError {
      await authorization.invalidate(context)
      throw error
    } catch {
      await authorization.invalidate(context)
      throw error
    }
  }

  /// Replaces custody with fresh keys and a fresh credential ID.
  ///
  /// The stable device ID is caller-owned and deliberately preserved. Existing
  /// credential material is not overwritten or silently repaired.
  public func replaceCredential(
    for deviceID: TrustedDeviceID,
    checkpointBeforePersistence: @escaping @Sendable (
      SecretSyncCustodyCredentialGeneration
    ) async throws -> Void
  ) async throws -> SecretSyncCustodyCredentialGeneration {
    try await createCredential(
      for: deviceID,
      checkpointBeforePersistence: checkpointBeforePersistence
    )
  }
}
