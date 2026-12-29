import ConvergenceKit
import Foundation

extension SecretSyncSecureEnclaveCustody {
  /// Strictly deletes both role records for the signed physical-proof host.
  ///
  /// This SPI is not product cleanup policy. It exists only so a separately
  /// signed host can prove that the production Keychain records are removable
  /// and then exercise the normal retrieval APIs to confirm absence.
  @_spi(SecretSyncPhysicalProof)
  public func removeCredentialForPhysicalProof(
    _ credentialID: DeviceCredentialID
  ) async throws {
    try await Self.removeCredentialRecords(credentialID) { credentialID, role in
      try await self.handleStore.removeStrict(
        credentialID: credentialID,
        role: role
      )
    }
  }

  /// Enforces the checkpoint-before-insert transaction used by production and
  /// deterministic tests. Caller-owned provisional state is never cleared here.
  static func persistCredentialGeneration(
    _ generation: SecretSyncCustodyCredentialGeneration,
    signingRecord: SecretSyncStoredKeyRecord,
    agreementRecord: SecretSyncStoredKeyRecord,
    checkpointBeforePersistence: @escaping @Sendable (
      SecretSyncCustodyCredentialGeneration
    ) async throws -> Void,
    insert: @escaping @Sendable (SecretSyncStoredKeyRecord) async throws -> Void,
    remove: @escaping @Sendable (
      DeviceCredentialID, SecretSyncStoredKeyRole
    ) async throws -> Void
  ) async throws -> SecretSyncCustodyCredentialGeneration {
    try await checkpointBeforePersistence(generation)
    do {
      try await insert(signingRecord)
      try await insert(agreementRecord)
      return generation
    } catch {
      let insertionFailure = error
      do {
        try await removeCredentialRecords(
          generation.credentialID,
          remove: remove
        )
      } catch {
        // Cleanup failures take precedence because the durable checkpoint must
        // remain actionable until both exact role records are known absent.
        throw error
      }
      throw insertionFailure
    }
  }

  /// Attempts both exact role removals. Missing records are already absent;
  /// the first other failure is surfaced only after both attempts complete.
  static func removeCredentialRecords(
    _ credentialID: DeviceCredentialID,
    remove: @escaping @Sendable (
      DeviceCredentialID, SecretSyncStoredKeyRole
    ) async throws -> Void
  ) async throws {
    var firstFailure: SecretSyncCustodyError?
    for role in [SecretSyncStoredKeyRole.signing, .agreement] {
      do {
        try await remove(credentialID, role)
      } catch SecretSyncCustodyError.missingHandle {
        // An absent exact role is the desired idempotent cleanup result.
      } catch let error as SecretSyncCustodyError {
        if firstFailure == nil {
          firstFailure = error
        }
      } catch {
        if firstFailure == nil {
          firstFailure = .cryptographicFailure
        }
      }
    }
    if let firstFailure {
      throw firstFailure
    }
  }
}
