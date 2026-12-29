// MARK: - IdentityKeyUnavailableReason

/// Why an opened estate cannot supply a signing identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityKeyUnavailableReason {
    /// The estate was opened without federation, or as a frozen snapshot.
    NotFederating,
    /// The manifest has a public identity, but the key store has no private key.
    Absent,
    /// The stored key belongs to a different public identity.
    Mismatch {
        /// The manifest's base64 STANDARD Ed25519 public key.
        manifest_public_key: String,
        /// The stored key's base64 STANDARD Ed25519 public key.
        stored_public_key: String,
    },
}
