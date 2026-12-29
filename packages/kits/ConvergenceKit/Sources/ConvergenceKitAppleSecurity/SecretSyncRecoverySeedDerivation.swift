import ConvergenceKit
import CryptoKit
import Foundation

/// Frozen HKDF-SHA256/P-256 rejection derivation for both recovery roles.
struct SecretSyncRecoverySeedDerivation: Sendable {
  typealias Expand = @Sendable (
    Data,
    SecretSyncRecoveryKeyRole,
    UInt32
  ) throws -> Data

  static let suiteIdentifier =
    "mootx01.secret-recovery.hkdf-sha256-p256-rejection.v2"
  static let salt = Data(
    "mootx01.secret-sync/global-recovery/master-seed/v2".utf8
  )
  private static let p256Order = Data([
    0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xbc, 0xe6, 0xfa, 0xad, 0xa7, 0x17, 0x9e, 0x84,
    0xf3, 0xb9, 0xca, 0xc2, 0xfc, 0x63, 0x25, 0x51,
  ])

  private let expand: Expand

  init(expand: @escaping Expand = Self.hkdfExpand) {
    self.expand = expand
  }

  func derive(
    masterSeed: Data,
    recoveryRecipientID: UUID
  ) throws -> SecretSyncRecoveryDerivedMaterial {
    guard masterSeed.count == 32 else {
      throw SecretSyncRecoveryError.invalidMasterSeed
    }
    let agreement = try deriveScalar(seed: masterSeed, role: .agreement)
    let authorization = try deriveScalar(
      seed: masterSeed,
      role: .authorizationSigning
    )
    guard agreement.scalar != authorization.scalar else {
      throw SecretSyncRecoveryError.roleCollision
    }
    let agreementKey: P256.KeyAgreement.PrivateKey
    let authorizationKey: P256.Signing.PrivateKey
    do {
      agreementKey = try P256.KeyAgreement.PrivateKey(
        rawRepresentation: agreement.scalar
      )
      authorizationKey = try P256.Signing.PrivateKey(
        rawRepresentation: authorization.scalar
      )
    } catch {
      throw SecretSyncRecoveryError.derivationExhausted
    }
    let agreementPublic = agreementKey.publicKey.x963Representation
    let authorizationPublic = authorizationKey.publicKey.x963Representation
    guard agreementPublic != authorizationPublic else {
      throw SecretSyncRecoveryError.roleCollision
    }
    guard
      let agreementID = Self.keyIdentifier(
        role: .agreement,
        publicKey: agreementPublic
      ),
      let authorizationID = Self.keyIdentifier(
        role: .authorizationSigning,
        publicKey: authorizationPublic
      ),
      agreementID != authorizationID
    else {
      throw SecretSyncRecoveryError.roleCollision
    }
    let agreementDescriptor = try KeyAgreementPublicKeyDescriptor(
      algorithmIdentifier: SecretSyncRecoveryKeyRole.agreement
        .algorithmIdentifier,
      keyIdentifier: agreementID,
      publicKeyBytes: agreementPublic
    )
    let authorizationDescriptor = try SigningPublicKeyDescriptor(
      algorithmIdentifier: SecretSyncRecoveryKeyRole.authorizationSigning
        .algorithmIdentifier,
      keyIdentifier: authorizationID,
      publicKeyBytes: authorizationPublic
    )
    return try SecretSyncRecoveryDerivedMaterial(
      descriptor: RecoveryRecipientDescriptor(
        recoveryRecipientID: recoveryRecipientID,
        keyAgreementPublicKey: agreementDescriptor,
        authorizationSigningPublicKey: authorizationDescriptor
      ),
      agreementPrivateKey: agreementKey,
      authorizationSigningPrivateKey: authorizationKey,
      agreementCounter: agreement.counter,
      authorizationSigningCounter: authorization.counter
    )
  }

  private func deriveScalar(
    seed: Data,
    role: SecretSyncRecoveryKeyRole
  ) throws -> (scalar: Data, counter: UInt32) {
    var counter: UInt32 = 0
    while true {
      let candidate = try expand(seed, role, counter)
      guard candidate.count == 32 else {
        throw SecretSyncRecoveryError.derivationExhausted
      }
      if !candidate.allSatisfy({ $0 == 0 }),
         candidate.lexicographicallyPrecedes(Self.p256Order)
      {
        return (candidate, counter)
      }
      guard counter < UInt32.max else {
        throw SecretSyncRecoveryError.derivationExhausted
      }
      counter += 1
    }
  }

  private static func hkdfExpand(
    seed: Data,
    role: SecretSyncRecoveryKeyRole,
    counter: UInt32
  ) throws -> Data {
    var counterBE = counter.bigEndian
    let counterBytes = withUnsafeBytes(of: &counterBE) { Data($0) }
    let info = Data(role.label.utf8) + Data([0]) + counterBytes
    let key = HKDF<SHA256>.deriveKey(
      inputKeyMaterial: SymmetricKey(data: seed),
      salt: Self.salt,
      info: info,
      outputByteCount: 32
    )
    return key.withUnsafeBytes { Data($0) }
  }
}
