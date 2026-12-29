import ConvergenceKit
import Foundation
import MootProductIdentity
import Security
import Testing

@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

@Suite("SecretSync Keychain and authorization")
struct SecretSyncKeychainAndAuthorizationTests {
  @Test("handle requests use production service names on the fake Keychain")
  func handleServicesDefaultToProduction() async throws {
    let keychain = RecordingKeychain()
    let store = SecretSyncKeychainHandleStore(keychain: keychain)
    try await checkHandleServices(
      store: store,
      keychain: keychain,
      signing: MootProductIdentity.Keychain.secretSyncSigningHandleService,
      agreement: MootProductIdentity.Keychain.secretSyncAgreementHandleService
    )
  }

  /// Proves the R-327 test-service seam routes both roles without changing defaults.
  @Test("handle service overrides route both roles without changing production defaults")
  func handleServiceOverrideRoutesBothRoles() async throws {
    let keychain = RecordingKeychain()
    let service = "ai.mootx01.test." + UUID().uuidString.lowercased()
    try await checkHandleServices(
      store: SecretSyncKeychainHandleStore(
        keychain: keychain, serviceOverride: service
      ),
      keychain: keychain,
      signing: service + ".signing",
      agreement: service + ".agreement"
    )
    try await checkHandleServices(
      store: SecretSyncKeychainHandleStore(keychain: keychain),
      keychain: keychain,
      signing: MootProductIdentity.Keychain.secretSyncSigningHandleService,
      agreement: MootProductIdentity.Keychain.secretSyncAgreementHandleService
    )
  }

  @Test("handle writes are ThisDeviceOnly, local, and default-group scoped")
  func handleAttributesAreFailClosed() async throws {
    let keychain = RecordingKeychain()
    let store = SecretSyncKeychainHandleStore(keychain: keychain)
    let record = fixtureStoredHandle(role: .signing)

    try await store.insert(record)
    let requests = await keychain.requests
    let request = try #require(requests.first)
    #expect(request.accessibility == .whenUnlockedThisDeviceOnly)
    #expect(request.synchronizable == false)
    #expect(request.usesDataProtectionKeychain)
    #expect(request.accessGroup == nil)
  }

  @Test("missing and corrupt reads never write or create")
  func readsNeverCreate() async throws {
    let keychain = RecordingKeychain(readResults: [
      .notFound,
      .success(Data([0x00])),
    ])
    let store = SecretSyncKeychainHandleStore(keychain: keychain)
    let credentialID = DeviceCredentialID(fixtureUUID(3))

    await #expect(throws: SecretSyncCustodyError.missingHandle) {
      try await store.record(for: credentialID, role: .signing)
    }
    await #expect(throws: SecretSyncCustodyError.corruptHandle) {
      try await store.record(for: credentialID, role: .signing)
    }
    #expect(await keychain.writeCount == 0)
  }

  @Test("missing entitlement is a fixed payload-free classification")
  func missingEntitlementClassificationIsStable() async throws {
    #expect(
      SecretSyncSystemKeychain.classifiedResult(
        for: errSecMissingEntitlement
      ) == .missingEntitlement
    )

    let keychain = MissingEntitlementKeychain()
    let store = SecretSyncKeychainHandleStore(keychain: keychain)
    let record = fixtureStoredHandle(role: .signing)

    await #expect(throws: SecretSyncCustodyError.missingEntitlement) {
      try await store.insert(record)
    }
    await #expect(throws: SecretSyncCustodyError.missingEntitlement) {
      try await store.record(
        for: record.credentialID,
        role: record.role
      )
    }
    await #expect(throws: SecretSyncCustodyError.missingEntitlement) {
      try await store.removeStrict(
        credentialID: record.credentialID,
        role: record.role
      )
    }
  }

  @Test("physical-proof cleanup strictly removes both production roles")
  func physicalProofCleanupRemovesBothRoles() async throws {
    let keychain = RecordingKeychain()
    let store = SecretSyncKeychainHandleStore(keychain: keychain)
    let credentialID = DeviceCredentialID(fixtureUUID(36))
    try await store.insert(
      fixtureStoredHandle(role: .signing, credentialID: credentialID)
    )
    try await store.insert(
      fixtureStoredHandle(role: .agreement, credentialID: credentialID)
    )
    let custody = SecretSyncSecureEnclaveCustody(
      handleStore: store,
      authorization: SecretSyncLocalAuthorization(
        operations: RecordingAuthorizationOperations(),
        foregroundState: MutableForegroundState(isActive: true)
      )
    )

    try await custody.removeCredentialForPhysicalProof(credentialID)

    await #expect(throws: SecretSyncCustodyError.missingHandle) {
      try await store.record(for: credentialID, role: .signing)
    }
    await #expect(throws: SecretSyncCustodyError.missingHandle) {
      try await store.record(for: credentialID, role: .agreement)
    }
  }
}

private func checkHandleServices(
  store: SecretSyncKeychainHandleStore,
  keychain: RecordingKeychain,
  signing: String,
  agreement: String
) async throws {
  for (role, service) in [(SecretSyncStoredKeyRole.signing, signing), (.agreement, agreement)] {
    let before = await keychain.requests.count
    let record = fixtureStoredHandle(role: role)
    try await store.insert(record)
    #expect(try await store.record(for: record.credentialID, role: role) == record)
    await store.remove(credentialID: record.credentialID, role: role)
    try await store.insert(record)
    try await store.removeStrict(credentialID: record.credentialID, role: role)
    let requests = await keychain.requests
    #expect(requests.dropFirst(before).map(\.service) == Array(repeating: service, count: 5))
  }
}
