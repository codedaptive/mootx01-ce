import ConvergenceKit
import Foundation
@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

struct CustodyFixture {
  let keychain: CustodyKeychain
  let store: SecretSyncKeychainHandleStore
  let custody: SecretSyncSecureEnclaveCustody
  let signing: SecretSyncStoredKeyRecord
  let agreement: SecretSyncStoredKeyRecord
  let generation: SecretSyncCustodyCredentialGeneration

  init(denyReads: Bool = false) throws {
    let signingID = UUID(uuidString: "11111111-1111-1111-1111-111111111111")!
    let agreementID = UUID(uuidString: "22222222-2222-2222-2222-222222222222")!
    let credentialID = DeviceCredentialID(UUID(uuidString: "33333333-3333-3333-3333-333333333333")!)
    let signingBytes = Data([0x04]) + Data(repeating: 0x11, count: 64)
    let agreementBytes = Data([0x04]) + Data(repeating: 0x22, count: 64)
    signing = SecretSyncStoredKeyRecord(credentialID: credentialID, handleID: signingID, role: .signing, opaqueKeyRepresentation: Data([1]), publicKeyBytes: signingBytes)
    agreement = SecretSyncStoredKeyRecord(credentialID: credentialID, handleID: agreementID, role: .agreement, opaqueKeyRepresentation: Data([2]), publicKeyBytes: agreementBytes)
    generation = try SecretSyncCustodyCredentialGeneration(
      deviceID: TrustedDeviceID(UUID(uuidString: "44444444-4444-4444-4444-444444444444")!),
      credentialID: credentialID,
      signingHandle: SigningPrivateKeyHandle(signingID),
      agreementHandle: KeyAgreementPrivateKeyHandle(agreementID),
      signingPublicKey: SigningPublicKeyDescriptor(algorithmIdentifier: SecretSyncAlgorithmRegistry.publicKeyEncoding, keyIdentifier: Data("11111111-1111-1111-1111-111111111111".utf8), publicKeyBytes: signingBytes),
      agreementPublicKey: KeyAgreementPublicKeyDescriptor(algorithmIdentifier: SecretSyncAlgorithmRegistry.publicKeyEncoding, keyIdentifier: Data("22222222-2222-2222-2222-222222222222".utf8), publicKeyBytes: agreementBytes))
    keychain = CustodyKeychain(denyReads: denyReads)
    store = SecretSyncKeychainHandleStore(keychain: keychain)
    custody = SecretSyncSecureEnclaveCustody(handleStore: store, authorization: SecretSyncLocalAuthorization(operations: CustodyAuthorization(), foregroundState: ActiveForeground()))
  }
  func seed() async throws {
    try await store.insert(signing)
    try await store.insert(agreement)
    await keychain.reset()
  }
}
