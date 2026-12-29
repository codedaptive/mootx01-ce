/// Why a requested or declared estate posture cannot be honoured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstatePostureMismatch {
    /// A transient estate has no key custody for the declared encryption.
    EncryptedDeclaredOnTransientEstate,
    /// Repairing a plaintext declaration over ciphertext requires the estate's key.
    EncryptedEstateKeyMissing,
    PlaintextRequestedOnNonPlaintextFile,
    EncryptedRequestedOnPlaintextFile,
    /// The manifest declares plaintext over a file that is not a plaintext
    /// SQLite database; the declaration is kept.
    PlaintextDeclaredOnNonPlaintextFile,
    /// A key is held for a legacy estate whose database file is absent or empty.
    KeyHeldForAbsentLegacyDatabase,
}
