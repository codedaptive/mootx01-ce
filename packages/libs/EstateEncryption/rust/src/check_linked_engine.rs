//! The engine gate every entry point runs first.

#[cfg(test)]
use crate::LINKED_ENGINE_OVERRIDE;
use crate::{MigrationResult, SQLITE_VERSION_FLOOR, check_cipher_linked, check_sqlite_version, live_cipher_version};

/// The engine gate every entry point runs first: the version check, then the cipher
/// check. The version check is first so a build that is both old and cipher-less
/// reports the version, which is the one the operator can act on by upgrading.
///
/// In a test build the override seam is read first, so the wiring tests can present a
/// version or cipher the live link does not have. An overridden check returns before
/// `live_cipher_version`, so it opens no connection and never calls
/// `sqlite_initialize_result`. Without an override the live link is checked. A release
/// build has no seam and always checks the live link.
pub(crate) fn check_linked_engine() -> MigrationResult<()> {
    #[cfg(test)]
    {
        let overridden = LINKED_ENGINE_OVERRIDE.with(|cell| cell.borrow().clone());
        if let Some(engine) = overridden {
            check_sqlite_version(engine.version_number, SQLITE_VERSION_FLOOR)?;
            return check_cipher_linked(engine.cipher_version.as_deref());
        }
    }
    check_sqlite_version(rusqlite::version_number(), SQLITE_VERSION_FLOOR)?;
    let cipher_version = live_cipher_version()?;
    check_cipher_linked(cipher_version.as_deref())
}
