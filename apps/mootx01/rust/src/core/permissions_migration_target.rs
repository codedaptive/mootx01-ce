//! core/permissions_migration_target.rs: the one rule `migrate_tiers`
//! applies to an existing entry of ours.

use crate::core::permissions::Tier;

/// The tier `migrate_tiers` moves an entry to, or `None` when it stays.
/// Only an `Ask` entry moves, and only when `classified` differs: an `Allow`
/// grant is never tightened and a `Deny` never loosened by a migration,
/// since the user's or an earlier install's placement outranks a later
/// default. Mirrors Swift `PermissionsWriter.migrationTarget`.
pub fn migration_target(current: Tier, classified: Tier) -> Option<Tier> {
    (current == Tier::Ask && classified != Tier::Ask).then_some(classified)
}

#[cfg(test)]
#[path = "permissions_migration_target_tests.rs"]
mod tests;
