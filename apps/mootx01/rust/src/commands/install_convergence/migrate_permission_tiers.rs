use std::path::Path;

use crate::core::clients::join_rel;
use crate::core::permissions;

/// Step 4. Only touches `~/.claude/settings.json` when it already carries at
/// least one of our permission entries (`permissions::has_any_moot_entries`):
/// never creates a Claude Code integration that was never installed. Runs the
/// two-pass composition install runs: `migrate_tiers` moves existing `ask`
/// entries onto the current tier (allow and deny entries stay), then `grant_tiered` adds anything still missing (a tool
/// added to the surface since the last install or upgrade).
pub fn migrate_permission_tiers(home: &Path) {
    let settings = join_rel(home, ".claude/settings.json");
    if !permissions::has_any_moot_entries(&settings) {
        return;
    }
    match permissions::migrate_tiers(&settings) {
        Ok(moved) if moved > 0 => {
            println!("  ✓ Re-tiered {moved} existing ARIA tool permission(s) to the current default")
        }
        Ok(_) => {}
        Err(e) => println!("  ✗ could not migrate Claude Code tool permissions: {e}"),
    }
    match permissions::grant_tiered(&settings) {
        Ok((a, k, d)) if a + k + d > 0 => println!("  ✓ Added {} new ARIA tool permission(s)", a + k + d),
        Ok(_) => {}
        Err(e) => println!("  ✗ could not add new Claude Code tool permissions: {e}"),
    }
}
