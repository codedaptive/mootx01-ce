import ConvergenceKit
import Darwin
import Foundation
import Testing
@testable import U3SignedHostApp
@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

private func withTemporaryHome(_ body: (URL, U3CustodyCheckpointStore) async throws -> Void) async throws {
  let home = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
  try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
  let old = getenv("CFFIXED_USER_HOME").map { String(cString: $0) }
  setenv("CFFIXED_USER_HOME", home.path, 1)
  defer {
    if let old { setenv("CFFIXED_USER_HOME", old, 1) } else { unsetenv("CFFIXED_USER_HOME") }
    try? FileManager.default.removeItem(at: home)
  }
  try #require(FileManager.default.homeDirectoryForCurrentUser.resolvingSymlinksInPath() == home.resolvingSymlinksInPath())
  let store = try U3CustodyCheckpointStore()
  try await body(home, store)
}

private func expectInvalidCheckpoint(_ body: () throws -> Void) {
  do { try body(); Issue.record("Expected invalidCheckpoint") }
  catch U3SignedHostFailure.invalidCheckpoint {}
  catch { Issue.record("Unexpected error: \(error)") }
}

@Suite("U3 checkpoint store and resume", .serialized)
struct U3CustodyCheckpointStoreTests {
  @Test func createsPrivateDirectory() async throws {
    try await withTemporaryHome { _, store in
      let attributes = try FileManager.default.attributesOfItem(atPath: URL(fileURLWithPath: store.checkpointPath).deletingLastPathComponent().path)
      #expect(attributes[.posixPermissions] as? Int == 0o700)
    }
  }

  @Test func writesPrivateRegularFileAndReadsEveryField() async throws {
    try await withTemporaryHome { _, store in
      let original = try CustodyFixture().generation
      let generation = try SecretSyncCustodyCredentialGeneration(
        deviceID: original.deviceID,
        credentialID: original.credentialID,
        signingHandle: original.signingHandle,
        agreementHandle: original.agreementHandle,
        signingPublicKey: SigningPublicKeyDescriptor(algorithmIdentifier: "u3-test-signing-label", keyIdentifier: original.signingPublicKey.keyIdentifier, publicKeyBytes: original.signingPublicKey.publicKeyBytes),
        agreementPublicKey: KeyAgreementPublicKeyDescriptor(algorithmIdentifier: "u3-test-agreement-label", keyIdentifier: original.agreementPublicKey.keyIdentifier, publicKeyBytes: original.agreementPublicKey.publicKeyBytes))
      try store.write(generation)
      let attributes = try FileManager.default.attributesOfItem(atPath: store.checkpointPath)
      #expect(attributes[.type] as? FileAttributeType == .typeRegular)
      #expect(attributes[.posixPermissions] as? Int == 0o600)
      let checkpoint = try #require(try store.read())
      #expect(checkpoint.deviceID == UUID(uuidString: "44444444-4444-4444-4444-444444444444"))
      #expect(checkpoint.credentialIDValue == UUID(uuidString: "33333333-3333-3333-3333-333333333333"))
      #expect(checkpoint.signingHandleID == UUID(uuidString: "11111111-1111-1111-1111-111111111111"))
      #expect(checkpoint.agreementHandleID == UUID(uuidString: "22222222-2222-2222-2222-222222222222"))
      #expect(checkpoint.signingAlgorithm == "u3-test-signing-label")
      #expect(checkpoint.signingKeyIdentifier == Data("11111111-1111-1111-1111-111111111111".utf8))
      #expect(checkpoint.signingPublicKey == Data([0x04]) + Data(repeating: 0x11, count: 64))
      #expect(checkpoint.agreementAlgorithm == "u3-test-agreement-label")
      #expect(checkpoint.agreementKeyIdentifier == Data("22222222-2222-2222-2222-222222222222".utf8))
      #expect(checkpoint.agreementPublicKey == Data([0x04]) + Data(repeating: 0x22, count: 64))
    }
  }

  @Test func readRefusesSymlinkToValidCheckpoint() async throws {
    try await withTemporaryHome { home, store in
      try store.write(CustodyFixture().generation)
      let target = home.appendingPathComponent("valid.json")
      try FileManager.default.moveItem(atPath: store.checkpointPath, toPath: target.path)
      try FileManager.default.createSymbolicLink(atPath: store.checkpointPath, withDestinationPath: target.path)
      expectInvalidCheckpoint { _ = try store.read() }
    }
  }

  @Test func refusesSymlinkDirectory() async throws {
    try await withTemporaryHome { home, store in
      let directory = URL(fileURLWithPath: store.checkpointPath).deletingLastPathComponent()
      let target = home.appendingPathComponent("other", isDirectory: true)
      try FileManager.default.moveItem(at: directory, to: target)
      try FileManager.default.createSymbolicLink(at: directory, withDestinationURL: target)
      expectInvalidCheckpoint { _ = try store.read() }
    }
  }

  @Test func refusesPublicDirectory() async throws {
    try await withTemporaryHome { _, store in
      let directory = URL(fileURLWithPath: store.checkpointPath).deletingLastPathComponent()
      try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: directory.path)
      expectInvalidCheckpoint { _ = try U3CustodyCheckpointStore() }
    }
  }

  @Test func refusesPublicFile() async throws {
    try await withTemporaryHome { _, store in
      try store.write(CustodyFixture().generation)
      try FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: store.checkpointPath)
      expectInvalidCheckpoint { _ = try store.read() }
    }
  }

  @Test func writeReplacesSymlinkWithoutChangingTarget() async throws {
    try await withTemporaryHome { home, store in
      let target = home.appendingPathComponent("target")
      let original = Data("do not overwrite".utf8)
      try original.write(to: target)
      try FileManager.default.createSymbolicLink(atPath: store.checkpointPath, withDestinationPath: target.path)
      try store.write(CustodyFixture().generation)
      #expect(try Data(contentsOf: target) == original)
      let attributes = try FileManager.default.attributesOfItem(atPath: store.checkpointPath)
      #expect(attributes[.type] as? FileAttributeType == .typeRegular)
    }
  }

  @Test func clearIsIdempotent() async throws {
    try await withTemporaryHome { _, store in
      try store.write(CustodyFixture().generation)
      try store.clear()
      #expect(!FileManager.default.fileExists(atPath: store.checkpointPath))
      #expect(try store.read().map { _ in true } == nil)
      try store.clear()
    }
  }

  @Test func mismatchedResumeRetainsEvidenceAndRecords() async throws {
    try await withTemporaryHome { _, checkpointStore in
      let fixture = try CustodyFixture()
      try await fixture.seed()
      let generation = fixture.generation
      let different = try SecretSyncCustodyCredentialGeneration(deviceID: generation.deviceID, credentialID: generation.credentialID, signingHandle: generation.signingHandle, agreementHandle: generation.agreementHandle, signingPublicKey: SigningPublicKeyDescriptor(algorithmIdentifier: generation.signingPublicKey.algorithmIdentifier, keyIdentifier: generation.signingPublicKey.keyIdentifier, publicKeyBytes: Data([0x04]) + Data(repeating: 0x33, count: 64)), agreementPublicKey: generation.agreementPublicKey)
      try checkpointStore.write(different)
      let before = try Data(contentsOf: URL(fileURLWithPath: checkpointStore.checkpointPath))
      do {
        try await U3SignedPhysicalProof().resumeInterruptedCustody(with: fixture.custody, checkpointStore: checkpointStore)
        Issue.record("Expected signingPublicKey mismatch")
      } catch U3SignedHostFailure.checkpointFieldMismatch(let field) {
        #expect(field == "signingPublicKey")
      } catch { Issue.record("Unexpected error: \(error)") }
      #expect(await fixture.keychain.requests.filter { $0 == "delete" }.isEmpty)
      #expect(try await fixture.store.record(for: fixture.signing.credentialID, role: .signing) == fixture.signing)
      #expect(try await fixture.store.record(for: fixture.agreement.credentialID, role: .agreement) == fixture.agreement)
      #expect(try checkpointStore.read().map { _ in true } == true)
      #expect(try Data(contentsOf: URL(fileURLWithPath: checkpointStore.checkpointPath)) == before)
    }
  }

  @Test func absentRecordsRetainCheckpoint() async throws {
    try await withTemporaryHome { _, checkpointStore in
      let fixture = try CustodyFixture()
      try checkpointStore.write(fixture.generation)
      do {
        try await U3SignedPhysicalProof().resumeInterruptedCustody(with: fixture.custody, checkpointStore: checkpointStore)
        Issue.record("Expected checkpointRecordsAbsent")
      } catch U3SignedHostFailure.checkpointRecordsAbsent {
      } catch { Issue.record("Unexpected error: \(error)") }
      #expect(await fixture.keychain.requests.filter { $0 == "delete" }.isEmpty)
      #expect(try checkpointStore.read().map { _ in true } == true)
    }
  }

  @Test func absentCheckpointDoesNotContactKeychain() async throws {
    try await withTemporaryHome { _, checkpointStore in
      let fixture = try CustodyFixture()
      try await U3SignedPhysicalProof().resumeInterruptedCustody(with: fixture.custody, checkpointStore: checkpointStore)
      #expect(await fixture.keychain.requests.isEmpty)
    }
  }
}
