// passage_policy_constants.rs: the passage tokenizer id, policy version and fingerprint prefix the binding records.

pub const PASSAGE_TOKENIZER_ID: &str = "corpus-alphanumeric-v1";
pub const PASSAGE_POLICY_VERSION: i64 = 1;
/// What every token-windows fingerprint starts with, whatever its format version.
pub(super) const TOKEN_WINDOWS_FINGERPRINT_PREFIX: &str = "token-windows";
