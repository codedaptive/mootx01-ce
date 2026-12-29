import ConvergenceKit
import CryptoKit

struct SecretSyncRecoveryDerivedMaterial: Sendable {
  let descriptor: RecoveryRecipientDescriptor
  let agreementPrivateKey: P256.KeyAgreement.PrivateKey
  let authorizationSigningPrivateKey: P256.Signing.PrivateKey
  let agreementCounter: UInt32
  let authorizationSigningCounter: UInt32
}
