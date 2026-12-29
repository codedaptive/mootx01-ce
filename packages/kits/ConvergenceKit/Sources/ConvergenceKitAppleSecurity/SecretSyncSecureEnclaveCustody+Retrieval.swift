import ConvergenceKit
import Foundation

extension SecretSyncSecureEnclaveCustody {
  /// Retrieves the signing descriptor after fresh authority authorization.
  public func signingPublicCredential(
    for credentialID: DeviceCredentialID
  ) async throws -> SigningPublicKeyDescriptor {
    let record = try await authorizedRecord(
      credentialID: credentialID,
      role: .signing
    )
    return try Self.signingDescriptor(record)
  }

  /// Retrieves the agreement descriptor after fresh authority authorization.
  public func keyAgreementPublicCredential(
    for credentialID: DeviceCredentialID
  ) async throws -> KeyAgreementPublicKeyDescriptor {
    let record = try await authorizedRecord(
      credentialID: credentialID,
      role: .agreement
    )
    return try Self.agreementDescriptor(record)
  }

  /// Retrieves the opaque signing handle after fresh authority authorization.
  public func signingPrivateKeyHandle(
    for credentialID: DeviceCredentialID
  ) async throws -> SigningPrivateKeyHandle {
    let record = try await authorizedRecord(
      credentialID: credentialID,
      role: .signing
    )
    return SigningPrivateKeyHandle(record.handleID)
  }

  /// Retrieves the opaque agreement handle after fresh authority authorization.
  public func keyAgreementPrivateKeyHandle(
    for credentialID: DeviceCredentialID
  ) async throws -> KeyAgreementPrivateKeyHandle {
    let record = try await authorizedRecord(
      credentialID: credentialID,
      role: .agreement
    )
    return KeyAgreementPrivateKeyHandle(record.handleID)
  }

  private func authorizedRecord(
    credentialID: DeviceCredentialID,
    role: SecretSyncStoredKeyRole
  ) async throws -> SecretSyncStoredKeyRecord {
    let context = try await authorization.authorityContext()
    do {
      let record = try await handleStore.record(
        for: credentialID,
        role: role
      )
      await authorization.invalidate(context)
      return record
    } catch let error as SecretSyncCustodyError {
      await authorization.invalidate(context)
      throw error
    } catch {
      await authorization.invalidate(context)
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }
}
