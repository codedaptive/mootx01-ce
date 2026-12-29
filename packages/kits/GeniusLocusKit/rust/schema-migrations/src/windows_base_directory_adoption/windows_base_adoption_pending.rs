// Whether the legacy base holds anything to adopt.

use std::path::Path;

use super::children::children;

/// True when the old base holds at least one child: the capsule has work, or
/// a refusal, ahead. The command asks this first so it prints nothing and
/// stops no daemon on the overwhelmingly common no-op run.
pub fn windows_base_adoption_pending(legacy_base: &Path) -> bool {
    children(legacy_base).map(|c| !c.is_empty()).unwrap_or(false)
}
