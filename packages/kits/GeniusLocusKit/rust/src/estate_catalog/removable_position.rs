// EstateCatalog removable position: the record `remove` deletes, or its refusal.

use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecordKind;

impl EstateCatalog {
    /// The index of the registered record `remove` deletes, or the refusal.
    /// The one implementation behind both `check_remove` and `remove`.
    pub(super) fn removable_position(&self, name: &str) -> Result<usize, EstateCatalogError> {
        let index = self
            .registered_position(name)
            .ok_or_else(|| EstateCatalogError::UnknownName(name.to_string()))?;
        if index == 0 {
            return Err(EstateCatalogError::CannotRemoveActive(name.to_string()));
        }
        if !self.records.iter().any(|r| r.kind == EstateRecordKind::Registered && r.name != name) {
            return Err(EstateCatalogError::CannotRemoveLastRegistered(name.to_string()));
        }
        Ok(index)
    }
}
