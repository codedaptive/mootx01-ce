import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

@Suite("SecretSync proof of possession millisecond encoding")
struct SecretSyncMillisecondEncodingTests {

  @Test("B1: an infinite expiry throws invalidProof on every challenge path, not a trap")
  func infiniteExpiryThrows() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(30))
    )
    let transcript = try fixtureTranscript(
      generation: generation,
      expiresAt: Date(timeIntervalSince1970: .infinity)
    )
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try transcript.canonicalBytes
    }
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try SecretSyncSigningProofChallenge(transcript: transcript)
    }
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try SecretSyncAgreementProofChallenge.create(transcript: transcript)
    }
  }

  @Test("B2: an expiry beyond UInt64 milliseconds throws invalidProof, not a trap")
  func expiryBeyondUInt64Throws() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(31))
    )
    let transcript = try fixtureTranscript(
      generation: generation,
      expiresAt: Date(timeIntervalSince1970: 2e16)
    )
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try transcript.canonicalBytes
    }
  }

  @Test("B2b: an expiry whose rounded milliseconds equal 2^64 throws invalidProof")
  func expiryAtTwoToThe64MillisecondsThrows() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(32))
    )
    // 18446744073709552.0 seconds times 1_000 rounds to exactly 2^64, one past UInt64.max.
    let transcript = try fixtureTranscript(
      generation: generation,
      expiresAt: Date(timeIntervalSince1970: 18446744073709552.0)
    )
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try transcript.canonicalBytes
    }
  }

  @Test("B3: a negative issue time throws invalidProof instead of clamping to zero")
  func negativeIssueTimeThrows() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(33))
    )
    // The transcript initialiser checks only expiresAt > issuedAt, so it accepts
    // this issue time. The refusal belongs to the encoding.
    let transcript = try fixtureTranscript(
      generation: generation,
      issuedAt: Date(timeIntervalSince1970: -1),
      expiresAt: Date(timeIntervalSince1970: 200)
    )
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try transcript.canonicalBytes
    }
  }

  @Test("B3b: a negative expiry throws invalidProof instead of clamping to zero")
  func negativeExpiryThrows() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(34))
    )
    let transcript = try fixtureTranscript(
      generation: generation,
      issuedAt: Date(timeIntervalSince1970: -2),
      expiresAt: Date(timeIntervalSince1970: -1)
    )
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try transcript.canonicalBytes
    }
  }

  @Test("B4: an expiry of 1.8e16 seconds encodes 18e18 milliseconds as 8 big-endian bytes")
  func largeExpiryEncodes() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(35))
    )
    let transcript = try fixtureTranscript(
      generation: generation,
      expiresAt: Date(timeIntervalSince1970: 1.8e16)
    )
    let milliseconds = try expiresAtMilliseconds(of: transcript)
    #expect(milliseconds == 18_000_000_000_000_000_000)
  }

  @Test("B4b: an expiry just below 2^64 milliseconds still encodes its rounded value")
  func expiryJustBelowTwoToThe64Encodes() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(36))
    )
    // 18446744073709548.0 seconds times 1_000 rounds to 2^64 - 4096.
    let transcript = try fixtureTranscript(
      generation: generation,
      expiresAt: Date(timeIntervalSince1970: 18446744073709548.0)
    )
    let milliseconds = try expiresAtMilliseconds(of: transcript)
    #expect(milliseconds == 18_446_744_073_709_547_520)
  }

  @Test("B5: NaN dates are refused by the transcript initialiser (regression pin)")
  func nanDatesRefusedByInitialiser() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(37))
    )
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try fixtureTranscript(
        generation: generation,
        expiresAt: Date(timeIntervalSince1970: .nan)
      )
    }
    #expect(throws: SecretSyncCustodyError.invalidProof) {
      try fixtureTranscript(
        generation: generation,
        issuedAt: Date(timeIntervalSince1970: .nan)
      )
    }
  }
}

/// Reads field 5 (expiresAt, in milliseconds) from a transcript's canonical bytes.
private func expiresAtMilliseconds(
  of transcript: SecretSyncProofOfPossessionTranscript
) throws -> UInt64 {
  let document = try SecretSyncCanonicalEncoding.decode(
    try transcript.canonicalBytes,
    expectedDomain: .deviceEnrollmentProof
  )
  let field = try #require(document.fields.first { $0.tag == 5 })
  #expect(field.value.count == 8)
  return field.value.reduce(UInt64(0)) { ($0 << 8) | UInt64($1) }
}
