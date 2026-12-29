//! `FileKeyDecision`: how an open keys a SQLite file, decided by the file (rulings R-32, R-38, R-55).

/// What an open does with the SQLite file at a path, decided from the file
/// itself (ruling R-32), never from whether a `db.key` happens to exist.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum FileKeyDecision {
    /// Open without a key. `pending` is true when the file is plaintext but
    /// the estate is meant to be whole-file encrypted (something is at the
    /// install key path, per `install_key_path_occupied`, or the configuration
    /// carried a key): "encryption pending: run
    /// `mootx01 upgrade`", which encrypts it with the same key.
    Plaintext { pending: bool },
    /// Open keyed with these 32 bytes (`PRAGMA key` / `ATTACH ... KEY`).
    Keyed(Vec<u8>),
}

/// Manual Debug: the key bytes never reach a log or a panic message.
impl std::fmt::Debug for FileKeyDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileKeyDecision::Plaintext { pending } => {
                f.debug_struct("Plaintext").field("pending", pending).finish()
            }
            FileKeyDecision::Keyed(_) => f.write_str("Keyed(<REDACTED>)"),
        }
    }
}
