import ConvergenceKit
import Foundation
import Security

extension SecretSyncSecureEnclaveCustody {
  static func generation(
    deviceID: TrustedDeviceID,
    credentialID: DeviceCredentialID,
    signingRecord: SecretSyncStoredKeyRecord,
    agreementRecord: SecretSyncStoredKeyRecord
  ) throws -> SecretSyncCustodyCredentialGeneration {
    SecretSyncCustodyCredentialGeneration(
      deviceID: deviceID,
      credentialID: credentialID,
      signingHandle: SigningPrivateKeyHandle(signingRecord.handleID),
      agreementHandle: KeyAgreementPrivateKeyHandle(agreementRecord.handleID),
      signingPublicKey: try signingDescriptor(signingRecord),
      agreementPublicKey: try agreementDescriptor(agreementRecord)
    )
  }

  static func signingDescriptor(
    _ record: SecretSyncStoredKeyRecord
  ) throws -> SigningPublicKeyDescriptor {
    guard record.role == .signing else {
      throw SecretSyncCustodyError.corruptHandle
    }
    return try SigningPublicKeyDescriptor(
      algorithmIdentifier: SecretSyncAlgorithmRegistry.publicKeyEncoding,
      keyIdentifier: Data(record.handleID.uuidString.lowercased().utf8),
      publicKeyBytes: record.publicKeyBytes
    )
  }

  static func agreementDescriptor(
    _ record: SecretSyncStoredKeyRecord
  ) throws -> KeyAgreementPublicKeyDescriptor {
    guard record.role == .agreement else {
      throw SecretSyncCustodyError.corruptHandle
    }
    return try KeyAgreementPublicKeyDescriptor(
      algorithmIdentifier: SecretSyncAlgorithmRegistry.publicKeyEncoding,
      keyIdentifier: Data(record.handleID.uuidString.lowercased().utf8),
      publicKeyBytes: record.publicKeyBytes
    )
  }

  static func privateKeyAccessControl() throws -> SecAccessControl {
    var creationError: Unmanaged<CFError>?
    guard
      let accessControl = SecAccessControlCreateWithFlags(
        nil,
        kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
        [.userPresence, .privateKeyUsage],
        &creationError
      )
    else {
      throw SecretSyncCustodyError.cryptographicFailure
    }
    return accessControl
  }
}
