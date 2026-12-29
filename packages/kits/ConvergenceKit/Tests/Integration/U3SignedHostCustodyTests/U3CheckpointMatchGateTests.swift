import ConvergenceKit
import Foundation
import Testing
@testable import U3SignedHostApp
@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

private func alteredCheckpoint(_ generation: SecretSyncCustodyCredentialGeneration, field: String) throws -> U3CustodyCheckpoint {
  let data = try JSONEncoder().encode(U3CustodyCheckpoint(generation))
  var object = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
  switch field {
  case "signingHandleID", "agreementHandleID": object[field] = "99999999-9999-9999-9999-999999999999"
  case "signingAlgorithm", "agreementAlgorithm": object[field] = "different"
  default: object[field] = Data([0xff]).base64EncodedString()
  }
  return try JSONDecoder().decode(U3CustodyCheckpoint.self, from: JSONSerialization.data(withJSONObject: object))
}

@Suite("U3 checkpoint match gate")
struct U3CheckpointMatchGateTests {
  @Test func matchingRecordsPassWithoutDeletion() async throws {
    let fixture = try CustodyFixture()
    try await fixture.seed()
    try await U3SignedPhysicalProof().requireCheckpointMatchesStoredRecords(U3CustodyCheckpoint(fixture.generation), custody: fixture.custody)
    #expect(await fixture.keychain.requests.filter { $0 == "delete" }.isEmpty)
  }

  @Test(arguments: ["signingHandleID", "signingAlgorithm", "signingKeyIdentifier", "signingPublicKey", "agreementHandleID", "agreementAlgorithm", "agreementKeyIdentifier", "agreementPublicKey"])
  func eachDisagreementIsNamedAndDoesNotDelete(field: String) async throws {
    let fixture = try CustodyFixture()
    try await fixture.seed()
    let checkpoint = try alteredCheckpoint(fixture.generation, field: field)
    do {
      try await U3SignedPhysicalProof().requireCheckpointMatchesStoredRecords(checkpoint, custody: fixture.custody)
      Issue.record("Expected checkpointFieldMismatch(\(field))")
    } catch U3SignedHostFailure.checkpointFieldMismatch(let actual) {
      #expect(actual == field)
    } catch { Issue.record("Unexpected error: \(error)") }
    #expect(await fixture.keychain.requests.filter { $0 == "delete" }.isEmpty)
  }

  @Test func absentRecordsAreRefused() async throws {
    let fixture = try CustodyFixture()
    do {
      try await U3SignedPhysicalProof().requireCheckpointMatchesStoredRecords(U3CustodyCheckpoint(fixture.generation), custody: fixture.custody)
      Issue.record("Expected checkpointRecordsAbsent")
    } catch U3SignedHostFailure.checkpointRecordsAbsent {
    } catch { Issue.record("Unexpected error: \(error)") }
    #expect(await fixture.keychain.requests.filter { $0 == "delete" }.isEmpty)
  }

  @Test func entitlementErrorPropagates() async throws {
    let fixture = try CustodyFixture(denyReads: true)
    await #expect(throws: SecretSyncCustodyError.missingEntitlement) {
      try await U3SignedPhysicalProof().requireCheckpointMatchesStoredRecords(U3CustodyCheckpoint(fixture.generation), custody: fixture.custody)
    }
    #expect(await fixture.keychain.requests.filter { $0 == "delete" }.isEmpty)
  }
}
