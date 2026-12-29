import ConvergenceKit
import Foundation

actor SecretSyncKeychainHandleStore {
  private static let maximumRecordByteCount = 16_384
  private let keychain: any SecretSyncKeychainOperating
  /// R-327 test-service seam; nil preserves each role's production service.
  private let serviceOverride: String?

  /// Creates the R-327 test-service seam: an override uses `<override>.<role>`;
  /// nil keeps the production signing and agreement services unchanged.
  init(
    keychain: any SecretSyncKeychainOperating = SecretSyncSystemKeychain(),
    serviceOverride: String? = nil
  ) {
    self.keychain = keychain
    self.serviceOverride = serviceOverride
  }

  func insert(_ record: SecretSyncStoredKeyRecord) async throws {
    guard
      !record.opaqueKeyRepresentation.isEmpty,
      record.opaqueKeyRepresentation.count <= Self.maximumRecordByteCount,
      record.publicKeyBytes.count == 65,
      record.publicKeyBytes.first == 0x04
    else {
      throw SecretSyncCustodyError.corruptHandle
    }
    let encoded: Data
    do {
      let encoder = PropertyListEncoder()
      encoder.outputFormat = .binary
      encoded = try encoder.encode(record)
    } catch {
      throw SecretSyncCustodyError.cryptographicFailure
    }
    switch await keychain.add(request(for: record, data: encoded)) {
    case .success:
      return
    case .duplicate:
      throw SecretSyncCustodyError.duplicateHandle
    case .missingEntitlement:
      throw SecretSyncCustodyError.missingEntitlement
    case .notFound, .failure:
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  func record(
    for credentialID: DeviceCredentialID,
    role: SecretSyncStoredKeyRole
  ) async throws -> SecretSyncStoredKeyRecord {
    let request = request(
      credentialID: credentialID,
      role: role,
      data: nil
    )
    let bytes: Data
    switch await keychain.read(request) {
    case .success(let result):
      guard let result else { throw SecretSyncCustodyError.corruptHandle }
      bytes = result
    case .notFound:
      throw SecretSyncCustodyError.missingHandle
    case .missingEntitlement:
      throw SecretSyncCustodyError.missingEntitlement
    case .duplicate, .failure:
      throw SecretSyncCustodyError.corruptHandle
    }
    guard !bytes.isEmpty, bytes.count <= Self.maximumRecordByteCount else {
      throw SecretSyncCustodyError.corruptHandle
    }
    do {
      let decoded = try PropertyListDecoder().decode(
        SecretSyncStoredKeyRecord.self,
        from: bytes
      )
      guard
        decoded.credentialID == credentialID,
        decoded.role == role,
        !decoded.opaqueKeyRepresentation.isEmpty,
        decoded.publicKeyBytes.count == 65,
        decoded.publicKeyBytes.first == 0x04
      else {
        throw SecretSyncCustodyError.corruptHandle
      }
      return decoded
    } catch let error as SecretSyncCustodyError {
      throw error
    } catch {
      throw SecretSyncCustodyError.corruptHandle
    }
  }

  func remove(
    credentialID: DeviceCredentialID,
    role: SecretSyncStoredKeyRole
  ) async {
    _ = await keychain.delete(
      request(credentialID: credentialID, role: role, data: nil)
    )
  }

  func removeStrict(
    credentialID: DeviceCredentialID,
    role: SecretSyncStoredKeyRole
  ) async throws {
    switch await keychain.delete(
      request(credentialID: credentialID, role: role, data: nil)
    ) {
    case .success:
      return
    case .notFound:
      throw SecretSyncCustodyError.missingHandle
    case .missingEntitlement:
      throw SecretSyncCustodyError.missingEntitlement
    case .duplicate, .failure:
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  private func request(
    for record: SecretSyncStoredKeyRecord,
    data: Data?
  ) -> SecretSyncKeychainRequest {
    request(
      credentialID: record.credentialID,
      role: record.role,
      data: data
    )
  }

  private func request(
    credentialID: DeviceCredentialID,
    role: SecretSyncStoredKeyRole,
    data: Data?
  ) -> SecretSyncKeychainRequest {
    SecretSyncKeychainRequest(
      service: serviceOverride.map { $0 + "." + role.rawValue } ?? role.service,
      account: credentialID.rawValue.uuidString.lowercased(),
      data: data,
      accessibility: .whenUnlockedThisDeviceOnly,
      synchronizable: false,
      usesDataProtectionKeychain: true
    )
  }
}
