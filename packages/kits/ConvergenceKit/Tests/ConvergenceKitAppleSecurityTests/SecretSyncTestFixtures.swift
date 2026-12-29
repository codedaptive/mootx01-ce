import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

func fixtureUUID(_ byte: UInt8) -> UUID {
  UUID(
    uuid: (
      byte, 0, 0, 0, 0, 0, 0, 0,
      0, 0, 0, 0, 0, 0, 0, byte
    ))
}

func fixtureDigest(_ byte: UInt8) throws -> SecretRecordDigest {
  try SecretRecordDigest(bytes: Data(repeating: byte, count: 32))
}

func fixtureStoredHandle(
  role: SecretSyncStoredKeyRole,
  credentialID: DeviceCredentialID = DeviceCredentialID(fixtureUUID(4)),
  handleID: UUID? = nil
) -> SecretSyncStoredKeyRecord {
  SecretSyncStoredKeyRecord(
    credentialID: credentialID,
    handleID: handleID ?? fixtureUUID(role == .signing ? 5 : 6),
    role: role,
    opaqueKeyRepresentation: Data(repeating: 0xA5, count: 48),
    publicKeyBytes: Data([0x04]) + Data(repeating: 0x11, count: 64)
  )
}
