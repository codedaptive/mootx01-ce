use super::matches;
use crate::drawer_operational::DrawerFeatureFlags;

/// Whether a drawer is vault-sourced: it carries the vault-class mark (bit 30)
/// or matches the rule. Every reader that keeps vault text on the device reads
/// this, never bit 30 alone: the Jev gate, the consolidation builders and
/// LocusKit's derived-drawer floor.
pub fn is_vault_sourced(operational_bitmap: i64, added_by: Option<&str>) -> bool {
    operational_bitmap & DrawerFeatureFlags::IS_VAULT_CLASS != 0 || matches(operational_bitmap, added_by)
}
