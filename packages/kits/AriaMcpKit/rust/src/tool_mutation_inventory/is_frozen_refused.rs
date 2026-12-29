//! `is_frozen_refused`: whether a frozen dispatcher refuses a tool by name.

use super::{ADDITIVE_WRITE_TOOLS, DESTRUCTIVE_TOOLS, MUTATION_TOOLS};

/// Every tool a frozen dispatcher refuses by name: anything that writes,
/// mutates, or deletes. Erasure is refused with the rest — a snapshot that
/// could be erased through is not a snapshot.
pub fn is_frozen_refused(tool: &str) -> bool {
    ADDITIVE_WRITE_TOOLS.contains(&tool)
        || MUTATION_TOOLS.contains(&tool)
        || DESTRUCTIVE_TOOLS.contains(&tool)
}
