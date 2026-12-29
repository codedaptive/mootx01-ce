import Foundation

// MARK: - IdentityKeyUnavailableReason

/// Why an open estate cannot supply a signing identity.
public enum IdentityKeyUnavailableReason: Sendable, Equatable {
    /// This instance was created or opened without federation, or opened frozen.
    case notFederating

    /// The manifest has a public key but its private key is absent from the store.
    case absent

    /// The stored key's public half differs from the manifest's base64 text.
    case mismatch(manifestPublicKey: String, storedPublicKey: String)
}
