//! The manager lane's SCRAM-SHA-256 constants (S-527; MOOTX01_CLI_INTERFACE §5.6), the same
//! values as the Swift `ManagerLaneSCRAM` and `ManagerLaneClient`.

/// The lane's one PBKDF2 count. A server-first message with any other count is refused
/// before any proof is computed.
pub(crate) const ITERATIONS: u32 = 600_000;
/// The setup salt's length in bytes.
pub(crate) const SALT_BYTE_COUNT: usize = 16;
/// SHA-256's output length: SaltedPassword, ClientKey, StoredKey, ServerKey and signatures.
pub(crate) const KEY_BYTE_COUNT: usize = 32;
/// The client nonce is base64 of this many random bytes (§5.6: at least 18).
pub(crate) const NONCE_BYTE_COUNT: usize = 18;
/// moot-mgr refuses a shorter new password, in grapheme clusters of its NFC form (§5.6),
/// which is what Swift's `String.count` counts.
pub(crate) const MINIMUM_PASSWORD_LENGTH: usize = 12;
/// No channel binding, no authzid.
pub(crate) const GS2_HEADER: &str = "n,,";
/// base64 of `GS2_HEADER`, the `c=` attribute of the client-final message.
pub(crate) const CHANNEL_BINDING: &str = "biws";
