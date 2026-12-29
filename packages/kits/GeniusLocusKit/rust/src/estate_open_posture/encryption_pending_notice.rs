// ENCRYPTION_PENDING_NOTICE: the notice an open reports for an encryption-pending estate.

/// The notice an open reports for an estate whose file is still plaintext
/// while a key exists for it (R-32): `mootx01 upgrade` encrypts it with
/// that key. GeniusLocusKit owns the wording; callers print it as given.
pub const ENCRYPTION_PENDING_NOTICE: &str = "encryption pending: run mootx01 upgrade";
