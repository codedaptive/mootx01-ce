import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

@Suite("SecretSync recovery adversarial confirmation")
struct SecretSyncRecoveryAdversarialTests {
  @Test("canonical frame rejects duplicate, reordered, truncated, and trailing fields")
  func malformedFrames() throws {
    let valid = try SecretSyncRecoveryFrame.encode([
      .init(tag: 1, value: Data("a".utf8)),
      .init(tag: 2, value: Data("b".utf8)),
    ])
    for mutated in [
      valid + Data([0]),
      Data(valid.dropLast()),
      try frameWithoutSorting(tags: [2, 1]),
      try frameWithoutSorting(tags: [1, 1]),
    ] {
      #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
        _ = try SecretSyncRecoveryFrame.decode(mutated)
      }
    }
  }

  @Test("constant-time equality covers every byte and rejects other lengths")
  func fixedLengthEquality() {
    let original = Data(repeating: 0x5a, count: 32)
    #expect(SecretSyncRecoveryFrame.constantTimeEqual32(original, original))
    for index in 0..<32 {
      var mutated = original
      mutated[index] ^= 1
      #expect(!SecretSyncRecoveryFrame.constantTimeEqual32(original, mutated))
    }
    #expect(!SecretSyncRecoveryFrame.constantTimeEqual32(original, Data(original.dropLast())))
  }
}
