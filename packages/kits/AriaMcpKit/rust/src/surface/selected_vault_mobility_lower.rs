use super::*;

/// Concrete selected-estate bridge for the vault lifecycle operations.
/// It consumes the typed lower receipts and never reads v1 text
/// or JSON back into a v2 result.
pub(super) struct SelectedVaultMobilityLower<'a> {
    pub(super) registry: &'a crate::estate_registry::EstateRegistry,
    pub(super) ledger: &'a crate::vault_tools::VaultJobLedger,
    pub(super) live_grant: Option<(locus_kit::adjectives::AdjectiveSensitivity, Uuid)>,
}
