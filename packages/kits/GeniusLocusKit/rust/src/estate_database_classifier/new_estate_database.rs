// new_estate_database.rs: the proof that a database read as new, bound to its identity.

use crate::estate_format::EstateFormatError;
use persistence_kit::Storage;

use super::estate_database_identity::EstateDatabaseIdentity;

/// Proof that a database read as S-195's new state before any store opened
/// on it, bound to that database's identity (`EstateDatabaseIdentity`). The
/// private field means only this crate can make one: a caller gets it from
/// `classify` (the storage's identity) or `sqlite_file` (the path's identity),
/// and nowhere else.
///
/// Each creation entry checks the binding with `is_for` on its own storage,
/// after its stamp read and before its first write: `EstateCoordinator::provision`
/// on the source store's storage and on a distinct backing storage that came
/// with a token (`EstateBackingStorage`), `create_current_layout` on the
/// estate's migration storage. A token for another database is refused there with
/// nothing written.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NewEstateDatabase {
    pub(super) identity: EstateDatabaseIdentity,
}

impl NewEstateDatabase {
    /// Whether this token was minted for the database `storage` is, by the
    /// identity rule on `EstateDatabaseIdentity`. `Err(Storage)` when the
    /// storage's identity cannot be computed (a SQLite parent directory that
    /// does not resolve). Public for the migration catalog's creation entry,
    /// which lives in another crate.
    #[doc(hidden)]
    pub fn is_for(&self, storage: &dyn Storage) -> Result<bool, EstateFormatError> {
        Ok(EstateDatabaseIdentity::of(storage)? == self.identity)
    }
}
