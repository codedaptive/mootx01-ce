import ConvergenceKit
import CryptoKit
import Foundation

@testable import ConvergenceKitAppleSecurity

struct SecretSyncCustodyPersistenceFixture {
  let generation: SecretSyncCustodyCredentialGeneration
  let signingRecord: SecretSyncStoredKeyRecord
  let agreementRecord: SecretSyncStoredKeyRecord
}

func custodyPersistenceFixture() throws
  -> SecretSyncCustodyPersistenceFixture
{
  let deviceID = TrustedDeviceID(fixtureUUID(0x81))
  let credentialID = DeviceCredentialID(fixtureUUID(0x82))
  let signingHandle = SigningPrivateKeyHandle(fixtureUUID(0x83))
  let agreementHandle = KeyAgreementPrivateKeyHandle(fixtureUUID(0x84))
  let signing = P256.Signing.PrivateKey()
  let agreement = P256.KeyAgreement.PrivateKey()
  let signingRecord = SecretSyncStoredKeyRecord(
    credentialID: credentialID,
    handleID: signingHandle.rawValue,
    role: .signing,
    opaqueKeyRepresentation: Data([0x01]),
    publicKeyBytes: signing.publicKey.x963Representation
  )
  let agreementRecord = SecretSyncStoredKeyRecord(
    credentialID: credentialID,
    handleID: agreementHandle.rawValue,
    role: .agreement,
    opaqueKeyRepresentation: Data([0x02]),
    publicKeyBytes: agreement.publicKey.x963Representation
  )
  return try SecretSyncCustodyPersistenceFixture(
    generation: SecretSyncCustodyCredentialGeneration(
      deviceID: deviceID,
      credentialID: credentialID,
      signingHandle: signingHandle,
      agreementHandle: agreementHandle,
      signingPublicKey: SigningPublicKeyDescriptor(
        algorithmIdentifier: SecretSyncAlgorithmRegistry.publicKeyEncoding,
        keyIdentifier: Data(signingHandle.rawValue.uuidString.utf8),
        publicKeyBytes: signingRecord.publicKeyBytes
      ),
      agreementPublicKey: KeyAgreementPublicKeyDescriptor(
        algorithmIdentifier: SecretSyncAlgorithmRegistry.publicKeyEncoding,
        keyIdentifier: Data(agreementHandle.rawValue.uuidString.utf8),
        publicKeyBytes: agreementRecord.publicKeyBytes
      )
    ),
    signingRecord: signingRecord,
    agreementRecord: agreementRecord
  )
}
