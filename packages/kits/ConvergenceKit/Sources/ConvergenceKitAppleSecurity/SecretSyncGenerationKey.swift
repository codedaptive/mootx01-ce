import CryptoKit
import Foundation

/// Opaque provider-owned 256-bit generation key.
public struct SecretSyncGenerationKey: Sendable {
  let symmetricKey: SymmetricKey

  /// Creates exactly 256 fresh random bits using CryptoKit.
  public static func generate() -> SecretSyncGenerationKey {
    SecretSyncGenerationKey(
      symmetricKey: SymmetricKey(size: .bits256)
    )
  }

  init(openedBytes: Data) throws {
    guard openedBytes.count == 32 else {
      throw SecretSyncV1CryptoError.invalidGenerationKey
    }
    self.init(symmetricKey: SymmetricKey(data: openedBytes))
  }

  // Test-only fixed OPEN fixtures need a known expected key. This remains
  // internal and creates no public raw-key or entropy-injection surface.
  init(fixtureBytes: Data) throws {
    try self.init(openedBytes: fixtureBytes)
  }

  init(symmetricKey: SymmetricKey) {
    self.symmetricKey = symmetricKey
  }

  var bitCount: Int { symmetricKey.bitCount }

  func withUnsafeBytes<Result>(
    _ body: (UnsafeRawBufferPointer) throws -> Result
  ) rethrows -> Result {
    try symmetricKey.withUnsafeBytes(body)
  }
}
