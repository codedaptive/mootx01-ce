import ConvergenceKit
import Foundation

/// Public, non-secret result of creating one role-separated credential pair.
public struct SecretSyncCustodyCredentialGeneration: Sendable, Hashable {
  public let deviceID: TrustedDeviceID
  public let credentialID: DeviceCredentialID
  public let signingHandle: SigningPrivateKeyHandle
  public let agreementHandle: KeyAgreementPrivateKeyHandle
  public let signingPublicKey: SigningPublicKeyDescriptor
  public let agreementPublicKey: KeyAgreementPublicKeyDescriptor
}
