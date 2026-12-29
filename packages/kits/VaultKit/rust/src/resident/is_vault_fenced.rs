//! `is_vault_fenced`: the export privacy fence, stated as a decision.

use locus_kit::adjectives::AdjectiveExportability;

/// True iff the given exportability blocks the drawer from crossing to the
/// vault. Matches the `VaultExportScope::Exportable` fence: only drawers with
/// exportability `Public` are eligible.
///
/// The fence is enforced at the `VaultBridge` export call (scope `Exportable`).
/// This function is the readable statement of the same rule, for the caller's
/// import path to decide whether a write-back is needed.
pub fn is_vault_fenced(exportability: AdjectiveExportability) -> bool {
    exportability != AdjectiveExportability::Public
}
