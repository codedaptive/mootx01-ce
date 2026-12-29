import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncProofOfPossession {
  static func signSoftwareFixture(
    challengeBytes: Data,
    privateKey: P256.Signing.PrivateKey
  ) throws -> Data {
    do {
      return try canonicalRawSignature(
        try privateKey.signature(for: challengeBytes)
      )
    } catch let error as SecretSyncCustodyError {
      throw error
    } catch {
      throw SecretSyncCustodyError.cryptographicFailure
    }
  }

  static func canonicalRawSignature(
    _ signature: P256.Signing.ECDSASignature
  ) throws -> Data {
    let order = Data([
      0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
      0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
      0xbc, 0xe6, 0xfa, 0xad, 0xa7, 0x17, 0x9e, 0x84,
      0xf3, 0xb9, 0xca, 0xc2, 0xfc, 0x63, 0x25, 0x51,
    ])
    let halfOrder = Data([
      0x7f, 0xff, 0xff, 0xff, 0x80, 0x00, 0x00, 0x00,
      0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
      0xde, 0x73, 0x7d, 0x56, 0xd3, 0x8b, 0xcf, 0x42,
      0x79, 0xdc, 0xe5, 0x61, 0x7e, 0x31, 0x92, 0xa8,
    ])
    var raw = signature.rawRepresentation
    guard raw.count == 64 else {
      throw SecretSyncCustodyError.cryptographicFailure
    }
    let scalar = Data(raw.suffix(32))
    if compare(scalar, halfOrder) > 0 {
      raw.replaceSubrange(32..<64, with: subtract(order, scalar))
    }
    return raw
  }

  static func verifySigning(
    _ proofBytes: Data,
    challengeBytes: Data,
    publicKey: SigningPublicKeyDescriptor
  ) throws -> Bool {
    guard isLowS(proofBytes) else { return false }
    let key: P256.Signing.PublicKey
    let signature: P256.Signing.ECDSASignature
    do {
      key = try P256.Signing.PublicKey(
        x963Representation: publicKey.publicKeyBytes
      )
      signature = try P256.Signing.ECDSASignature(
        rawRepresentation: proofBytes
      )
    } catch {
      throw SecretSyncCustodyError.invalidProof
    }
    return key.isValidSignature(signature, for: challengeBytes)
  }

  private static func isLowS(_ signature: Data) -> Bool {
    let halfOrder = Data([
      0x7f, 0xff, 0xff, 0xff, 0x80, 0x00, 0x00, 0x00,
      0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
      0xde, 0x73, 0x7d, 0x56, 0xd3, 0x8b, 0xcf, 0x42,
      0x79, 0xdc, 0xe5, 0x61, 0x7e, 0x31, 0x92, 0xa8,
    ])
    guard signature.count == 64 else { return false }
    let r = signature.prefix(32)
    let s = signature.suffix(32)
    return r.contains { $0 != 0 }
      && s.contains { $0 != 0 }
      && compare(Data(s), halfOrder) <= 0
  }

  private static func compare(_ lhs: Data, _ rhs: Data) -> Int {
    for (left, right) in zip(lhs, rhs) {
      if left < right { return -1 }
      if left > right { return 1 }
    }
    return 0
  }

  private static func subtract(_ lhs: Data, _ rhs: Data) -> Data {
    let left = [UInt8](lhs)
    let right = [UInt8](rhs)
    var output = [UInt8](repeating: 0, count: left.count)
    var borrow = 0
    for index in stride(from: left.count - 1, through: 0, by: -1) {
      var value = Int(left[index]) - Int(right[index]) - borrow
      if value < 0 {
        value += 256
        borrow = 1
      } else {
        borrow = 0
      }
      output[index] = UInt8(value)
    }
    return Data(output)
  }
}
