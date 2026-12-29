import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncKeychainAndAuthorizationTests {
  @Test("authority contexts are fresh while one foreground session is reusable")
  func authorizationScopesStaySeparate() async throws {
    let operations = RecordingAuthorizationOperations()
    let foregroundState = MutableForegroundState(isActive: true)
    let authorization = SecretSyncLocalAuthorization(
      operations: operations,
      foregroundState: foregroundState
    )

    let first = try await authorization.authorityContext()
    await authorization.invalidate(first)
    let second = try await authorization.authorityContext()
    await authorization.invalidate(second)
    let session = try await authorization.beginForegroundSession()
    let reusedOne = try await session.authorizedContext()
    let reusedTwo = try await session.authorizedContext()
    await session.invalidate()

    #expect(first.identifier != second.identifier)
    #expect(reusedOne.identifier == reusedTwo.identifier)
    #expect(await operations.authorityRequestCount == 2)
    #expect(await operations.foregroundRequestCount == 1)
  }

  @Test("background scope denies before authorization or Keychain access")
  func backgroundDeniesPrivateOperations() async throws {
    let operations = RecordingAuthorizationOperations()
    let foregroundState = MutableForegroundState(isActive: true)
    let authorization = SecretSyncLocalAuthorization(
      operations: operations,
      foregroundState: foregroundState
    )

    await #expect(throws: SecretSyncCustodyError.backgroundOperationDenied) {
      try await authorization.context(for: .background)
    }
    #expect(await operations.requestCount == 0)
  }

  @Test("foreground session creation denies before authorization when inactive")
  func inactiveSessionCreationDeniesBeforeAuthorization() async throws {
    let operations = RecordingAuthorizationOperations()
    let foregroundState = MutableForegroundState(isActive: false)
    let authorization = SecretSyncLocalAuthorization(
      operations: operations,
      foregroundState: foregroundState
    )

    await #expect(throws: SecretSyncCustodyError.backgroundOperationDenied) {
      try await authorization.beginForegroundSession()
    }
    #expect(await operations.requestCount == 0)
  }

  @Test("foreground transition revokes the session before Keychain access")
  func foregroundTransitionRevokesBeforeKeychain() async throws {
    let keychain = RecordingKeychain()
    let operations = RecordingAuthorizationOperations()
    let foregroundState = MutableForegroundState(isActive: true)
    let authorization = SecretSyncLocalAuthorization(
      operations: operations,
      foregroundState: foregroundState
    )
    let custody = SecretSyncSecureEnclaveCustody(
      handleStore: SecretSyncKeychainHandleStore(keychain: keychain),
      authorization: authorization
    )
    let credentialID = DeviceCredentialID(fixtureUUID(31))
    let session = try await authorization.beginForegroundSession()

    await foregroundState.setActive(false)
    await #expect(throws: SecretSyncCustodyError.backgroundOperationDenied) {
      try await custody.openRecipientGenerationKey(
        Data(repeating: 0, count: 113),
        privateKeyHandle: KeyAgreementPrivateKeyHandle(fixtureUUID(32)),
        credentialID: credentialID,
        context: try fixtureEnvelopeContext(
          recipientCredentialID: credentialID
        ),
        session: session
      )
    }

    #expect(await keychain.requests.isEmpty)
    #expect(await operations.invalidationCount == 1)
  }

  @Test("mislabeled recipient context is rejected before Keychain access")
  func mismatchedRecipientIsRejectedBeforeKeychain() async throws {
    let keychain = RecordingKeychain()
    let handleStore = SecretSyncKeychainHandleStore(keychain: keychain)
    let operations = RecordingAuthorizationOperations()
    let foregroundState = MutableForegroundState(isActive: true)
    let authorization = SecretSyncLocalAuthorization(
      operations: operations,
      foregroundState: foregroundState
    )
    let custody = SecretSyncSecureEnclaveCustody(
      handleStore: handleStore,
      authorization: authorization
    )
    let credentialID = DeviceCredentialID(fixtureUUID(33))
    let handleID = fixtureUUID(34)
    try await handleStore.insert(
      fixtureStoredHandle(
        role: .agreement,
        credentialID: credentialID,
        handleID: handleID
      )
    )
    await keychain.resetRequests()
    let session = try await authorization.beginForegroundSession()

    await #expect(throws: SecretSyncCustodyError.invalidProof) {
      try await custody.openRecipientGenerationKey(
        Data(repeating: 0, count: 113),
        privateKeyHandle: KeyAgreementPrivateKeyHandle(handleID),
        credentialID: credentialID,
        context: try fixtureEnvelopeContext(
          recipientCredentialID: DeviceCredentialID(fixtureUUID(35))
        ),
        session: session
      )
    }

    #expect(await keychain.requests.isEmpty)
  }
}

private func fixtureEnvelopeContext(
  recipientCredentialID: DeviceCredentialID
) throws -> SecretSyncRecipientEnvelopeContext {
  SecretSyncRecipientEnvelopeContext(
    boundContext: try SecretSyncV1BoundContext(
      scopeID: SecretScopeID(fixtureUUID(36)),
      scopeSnapshotDigest: fixtureDigest(0x81),
      policyEpoch: 1,
      policyDigest: fixtureDigest(0x82),
      generationID: SecretGenerationID(fixtureUUID(37)),
      formatVersion: 1
    ),
    recipientCredentialID: recipientCredentialID
  )
}
