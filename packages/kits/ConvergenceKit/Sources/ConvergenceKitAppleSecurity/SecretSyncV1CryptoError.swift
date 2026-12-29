/// Stable payload-free failures emitted by SecretSync v1 crypto providers.
public enum SecretSyncV1CryptoError: Error, Sendable, Equatable {
  case invalidBinding
  case invalidPublicKeyEncoding
  case invalidSignatureEncoding
  case highSSignature
  case signatureFailure
  case invalidGenerationKey
  case invalidEnvelope
  case invalidPayload
  case authenticationFailed
}
