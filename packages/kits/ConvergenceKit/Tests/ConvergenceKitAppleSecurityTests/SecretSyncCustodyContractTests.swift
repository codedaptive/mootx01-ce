import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

@Suite("SecretSync custody contracts")
struct SecretSyncCustodyContractTests {
  @Test("durable checkpoint precedes both handle inserts")
  func durableCheckpointPrecedesHandlePersistence() async throws {
    let fixture = try custodyPersistenceFixture()
    let probe = SecretSyncCustodyPersistenceProbe()

    let returned = try await SecretSyncSecureEnclaveCustody
      .persistCredentialGeneration(
        fixture.generation,
        signingRecord: fixture.signingRecord,
        agreementRecord: fixture.agreementRecord,
        checkpointBeforePersistence: { generation in
          #expect(generation == fixture.generation)
          await probe.record(.checkpoint)
        },
        insert: { record in
          await probe.record(record.role == .signing ? .insertSigning : .insertAgreement)
        },
        remove: { _, role in
          await probe.record(role == .signing ? .removeSigning : .removeAgreement)
        }
      )

    #expect(returned == fixture.generation)
    #expect(
      await probe.events == [.checkpoint, .insertSigning, .insertAgreement]
    )
  }

  @Test("checkpoint failure performs zero inserts and zero cleanup writes")
  func checkpointFailurePerformsNoPersistence() async throws {
    let fixture = try custodyPersistenceFixture()
    let probe = SecretSyncCustodyPersistenceProbe()

    await #expect(throws: SecretSyncCustodyError.authorizationFailed) {
      _ = try await SecretSyncSecureEnclaveCustody.persistCredentialGeneration(
        fixture.generation,
        signingRecord: fixture.signingRecord,
        agreementRecord: fixture.agreementRecord,
        checkpointBeforePersistence: { _ in
          await probe.record(.checkpoint)
          throw SecretSyncCustodyError.authorizationFailed
        },
        insert: { _ in await probe.record(.insertSigning) },
        remove: { _, _ in await probe.record(.removeSigning) }
      )
    }
    #expect(await probe.events == [.checkpoint])
  }

  @Test("insert failure attempts both removals and gives cleanup error precedence")
  func insertFailureUsesStrictRollback() async throws {
    let fixture = try custodyPersistenceFixture()
    let probe = SecretSyncCustodyPersistenceProbe()

    await #expect(throws: SecretSyncCustodyError.missingEntitlement) {
      _ = try await SecretSyncSecureEnclaveCustody.persistCredentialGeneration(
        fixture.generation,
        signingRecord: fixture.signingRecord,
        agreementRecord: fixture.agreementRecord,
        checkpointBeforePersistence: { _ in await probe.record(.checkpoint) },
        insert: { record in
          if record.role == .agreement {
            await probe.record(.insertAgreement)
            throw SecretSyncCustodyError.duplicateHandle
          }
          await probe.record(.insertSigning)
        },
        remove: { _, role in
          await probe.record(role == .signing ? .removeSigning : .removeAgreement)
          if role == .signing {
            throw SecretSyncCustodyError.missingHandle
          }
          throw SecretSyncCustodyError.missingEntitlement
        }
      )
    }
    #expect(
      await probe.events == [
        .checkpoint, .insertSigning, .insertAgreement,
        .removeSigning, .removeAgreement,
      ]
    )
  }

  @Test("first insert failure still attempts both exact role removals")
  func firstInsertFailureUsesStrictRollback() async throws {
    let fixture = try custodyPersistenceFixture()
    let probe = SecretSyncCustodyPersistenceProbe()

    await #expect(throws: SecretSyncCustodyError.duplicateHandle) {
      _ = try await SecretSyncSecureEnclaveCustody.persistCredentialGeneration(
        fixture.generation,
        signingRecord: fixture.signingRecord,
        agreementRecord: fixture.agreementRecord,
        checkpointBeforePersistence: { _ in await probe.record(.checkpoint) },
        insert: { _ in
          await probe.record(.insertSigning)
          throw SecretSyncCustodyError.duplicateHandle
        },
        remove: { _, role in
          await probe.record(role == .signing ? .removeSigning : .removeAgreement)
          throw SecretSyncCustodyError.missingHandle
        }
      )
    }
    #expect(
      await probe.events == [
        .checkpoint, .insertSigning, .removeSigning, .removeAgreement,
      ]
    )
  }

  @Test("strict removal treats missing as absent and still attempts both roles")
  func strictRemovalIsIdempotentAndComplete() async throws {
    let credentialID = DeviceCredentialID(fixtureUUID(0x91))
    let probe = SecretSyncCustodyPersistenceProbe()

    try await SecretSyncSecureEnclaveCustody.removeCredentialRecords(
      credentialID
    ) { _, role in
      await probe.record(role == .signing ? .removeSigning : .removeAgreement)
      throw SecretSyncCustodyError.missingHandle
    }

    #expect(await probe.events == [.removeSigning, .removeAgreement])
  }

  @Test("signing and agreement generations stay role-distinct")
  func roleDistinctHandlesAndDescriptors() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let generation = try await provider.createGeneration(
      for: TrustedDeviceID(fixtureUUID(1))
    )

    #expect(generation.signingHandle.rawValue != generation.agreementHandle.rawValue)
    #expect(
      generation.signingPublicKey.keyIdentifier
        != generation.agreementPublicKey.keyIdentifier
    )
    #expect(
      generation.signingPublicKey.publicKeyBytes
        != generation.agreementPublicKey.publicKeyBytes
    )
  }

  @Test("replacement preserves device identity and rotates credential identity")
  func replacementUsesFreshCredentialID() async throws {
    let provider = SecretSyncTestOnlyCustodyProvider()
    let deviceID = TrustedDeviceID(fixtureUUID(2))
    let first = try await provider.createGeneration(for: deviceID)
    let second = try await provider.createGeneration(for: deviceID)

    #expect(first.deviceID == second.deviceID)
    #expect(first.credentialID != second.credentialID)
    #expect(first.signingHandle != second.signingHandle)
    #expect(first.agreementHandle != second.agreementHandle)
  }
}
