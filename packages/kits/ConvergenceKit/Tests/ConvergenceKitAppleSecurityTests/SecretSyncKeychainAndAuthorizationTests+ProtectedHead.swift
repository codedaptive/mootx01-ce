import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncKeychainAndAuthorizationTests {
  @Test("protected heads reject rollback, same-epoch forks, and wrong predecessor")
  func protectedHeadIsMonotonic() async throws {
    let keychain = RecordingKeychain()
    let store = SecretSyncProtectedHeadStore(keychain: keychain)
    let first = try fixtureHead(epoch: 4, byte: 0x14)
    let next = try fixtureHead(epoch: 5, byte: 0x15)

    try await store.initialize(first)
    #expect(try await store.protectedHead(for: first.scopeID) == first)
    await #expect(throws: SecretSyncCustodyError.rollbackDetected) {
      try await store.advance(
        SecretSyncProtectedHeadAdvance(
          expectedHead: first,
          predecessorHeadDigest: try fixtureDigest(0xFF),
          candidate: next
        )
      )
    }
    try await store.advance(
      SecretSyncProtectedHeadAdvance(
        expectedHead: first,
        predecessorHeadDigest: first.headCommitDigest,
        candidate: next
      )
    )
    let fork = try fixtureHead(epoch: 5, byte: 0x25)
    await #expect(throws: SecretSyncCustodyError.rollbackDetected) {
      try await store.advance(
        SecretSyncProtectedHeadAdvance(
          expectedHead: next,
          predecessorHeadDigest: next.headCommitDigest,
          candidate: fork
        )
      )
    }
  }

  @Test("append-only floor survives an interleaved stale writer")
  func protectedHeadSurvivesStaleConcurrentWriter() async throws {
    let keychain = StaleWriteCoordinatingKeychain(lowerEpoch: 11)
    let firstStore = SecretSyncProtectedHeadStore(keychain: keychain)
    let secondStore = SecretSyncProtectedHeadStore(keychain: keychain)
    let epochTen = try fixtureHead(epoch: 10, byte: 0x40)
    let epochEleven = try fixtureHead(epoch: 11, byte: 0x41)
    let epochTwelve = try fixtureHead(epoch: 12, byte: 0x42)
    try await firstStore.initialize(epochTen)

    async let staleAdvance: Void = firstStore.advance(
      SecretSyncProtectedHeadAdvance(
        expectedHead: epochTen,
        predecessorHeadDigest: epochTen.headCommitDigest,
        candidate: epochEleven
      )
    )
    await keychain.waitUntilLowerAddIsHeld()
    try await secondStore.advance(
      SecretSyncProtectedHeadAdvance(
        expectedHead: epochTen,
        predecessorHeadDigest: epochTen.headCommitDigest,
        candidate: epochTwelve
      )
    )
    _ = try? await staleAdvance

    #expect(try await firstStore.protectedHead(for: epochTen.scopeID) == epochTwelve)
  }

  @Test("protected-head history fails closed on corrupt and duplicate entries")
  func protectedHeadRejectsCorruptAndDuplicateHistory() async throws {
    let corruptKeychain = RecordingKeychain()
    let corruptStore = SecretSyncProtectedHeadStore(keychain: corruptKeychain)
    let head = try fixtureHead(epoch: 20, byte: 0x50)
    try await corruptStore.initialize(head)
    let initialRequest = try #require(await corruptKeychain.requests.first)
    await corruptKeychain.seed(
      service: initialRequest.service,
      account: "corrupt",
      data: Data([0x00])
    )
    await #expect(throws: SecretSyncCustodyError.corruptProtectedHead) {
      try await corruptStore.protectedHead(for: head.scopeID)
    }

    let duplicateKeychain = RecordingKeychain()
    let duplicateStore = SecretSyncProtectedHeadStore(keychain: duplicateKeychain)
    try await duplicateStore.initialize(head)
    let duplicateRequest = try #require(await duplicateKeychain.requests.first)
    await duplicateKeychain.seed(
      service: duplicateRequest.service,
      account: "duplicate",
      data: try encodeHead(head)
    )
    await #expect(throws: SecretSyncCustodyError.corruptProtectedHead) {
      try await duplicateStore.protectedHead(for: head.scopeID)
    }
  }

  @Test("protected-head history rejects conflicting highest-epoch ties")
  func protectedHeadRejectsHighestEpochTie() async throws {
    let keychain = RecordingKeychain()
    let store = SecretSyncProtectedHeadStore(keychain: keychain)
    let head = try fixtureHead(epoch: 30, byte: 0x60)
    let fork = try fixtureHead(epoch: 30, byte: 0x70)
    try await store.initialize(head)
    let initialRequest = try #require(await keychain.requests.first)
    await keychain.seed(
      service: initialRequest.service,
      account: "same-epoch-fork",
      data: try encodeHead(fork)
    )

    await #expect(throws: SecretSyncCustodyError.rollbackDetected) {
      try await store.protectedHead(for: head.scopeID)
    }
  }
}

private func fixtureHead(
  epoch: UInt64,
  byte: UInt8
) throws -> SecretBootstrapFreshnessCommitment {
  try SecretBootstrapFreshnessCommitment(
    scopeID: SecretScopeID(fixtureUUID(7)),
    latestPolicyEpoch: epoch,
    headCommitDigest: fixtureDigest(byte),
    policyDigest: fixtureDigest(byte &+ 1)
  )
}

private func encodeHead(
  _ head: SecretBootstrapFreshnessCommitment
) throws -> Data {
  let encoder = PropertyListEncoder()
  encoder.outputFormat = .binary
  return try encoder.encode(head)
}
