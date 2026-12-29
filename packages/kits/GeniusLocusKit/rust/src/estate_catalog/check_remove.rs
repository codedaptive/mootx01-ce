// EstateCatalog removal check: whether `remove` would succeed.

use super::EstateCatalog;
use super::EstateCatalogError;

impl EstateCatalog {
    /// Check whether `remove` would succeed. Saves and changes nothing.
    /// Callers that destroy an estate's files or keys call it first, so they
    /// refuse before any destruction.
    ///
    /// Returns exactly the refusal `remove` returns, in this order:
    /// - `UnknownName` when no registered record has the name.
    /// - `CannotRemoveActive` when that registered record is at the head. A
    ///   transient record of the same name at the head is not that record.
    /// - `CannotRemoveLastRegistered` when it is the only registered record,
    ///   whatever transient record is at the head.
    pub fn check_remove(&self, name: &str) -> Result<(), EstateCatalogError> {
        self.removable_position(name).map(|_| ())
    }
}
