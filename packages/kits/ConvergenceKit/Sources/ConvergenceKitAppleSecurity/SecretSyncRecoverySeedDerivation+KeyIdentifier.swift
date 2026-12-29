import CryptoKit
import Foundation

extension SecretSyncRecoverySeedDerivation {
  static func keyIdentifier(
    role: SecretSyncRecoveryKeyRole,
    publicKey: Data
  ) -> Data? {
    guard publicKey.count == 65, publicKey.first == 0x04 else {
      return nil
    }
    let domain = Data(role.keyIdentifierDomain.utf8)
    let algorithm = Data(role.algorithmIdentifier.utf8)
    guard
      domain.count <= Int(UInt16.max),
      algorithm.count <= Int(UInt16.max),
      publicKey.count <= Int(UInt16.max)
    else {
      return nil
    }
    var frame = Data()
    frame.append(uint16(UInt16(domain.count)))
    frame.append(domain)
    frame.append(uint16(UInt16(algorithm.count)))
    frame.append(algorithm)
    frame.append(uint16(UInt16(publicKey.count)))
    frame.append(publicKey)
    return Data(SHA256.hash(data: frame))
  }

  private static func uint16(_ value: UInt16) -> Data {
    var value = value.bigEndian
    return withUnsafeBytes(of: &value) { Data($0) }
  }
}
