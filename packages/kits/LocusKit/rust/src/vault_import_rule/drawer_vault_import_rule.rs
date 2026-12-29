use super::{is_vault_sourced, matches};
use crate::drawer::Drawer;

impl Drawer {
    /// Whether this drawer matches the vault-import rule ([`matches`]),
    /// whatever its bit 30 says.
    pub fn matches_vault_import_rule(&self) -> bool {
        matches(self.operational_bitmap, Some(&self.added_by))
    }

    /// Whether this drawer is vault-sourced: bit 30 or the vault-import rule
    /// ([`is_vault_sourced`]).
    pub fn is_vault_sourced(&self) -> bool {
        is_vault_sourced(self.operational_bitmap, Some(&self.added_by))
    }
}
