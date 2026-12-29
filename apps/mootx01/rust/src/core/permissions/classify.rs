//! `classify`: a tool's default permission tier (the order of checks is on the function).

use super::tier_tables::{
    ADDITIVE_WRITE_TOOLS, ALLOWED_MUTATION_TOOLS, DESTRUCTIVE_TOOLS, MUTATION_TOOLS, READ_TOOLS,
};
use super::Tier;

/// Default permission tier for a tool (MOOTX01_CLI_SPEC § 5.24, "Client
/// permission tiers"). Mirrors the Swift `PermissionsWriter.classify`
/// exactly — both verticals must place the same tool in the same tier.
///
/// Checked in order: `DESTRUCTIVE_TOOLS` deny; `ALLOWED_MUTATION_TOOLS`
/// allow; every other `MUTATION_TOOLS` entry asks; `READ_TOOLS` and
/// `ADDITIVE_WRITE_TOOLS` allow. Exhaustive name-table based: verb semantics
/// cannot be inferred from a generic name pattern the way "ends in _status"
/// can. A tool absent from every table (a brand-new addition not yet
/// triaged) lands in `Ask`, the safe middle — and
/// `explicitly_classified_tools` lets a test catch that omission instead of
/// shipping it silently.
pub fn classify(tool: &str) -> Tier {
    if DESTRUCTIVE_TOOLS.contains(&tool) {
        return Tier::Deny;
    }
    if ALLOWED_MUTATION_TOOLS.contains(&tool) {
        return Tier::Allow;
    }
    if MUTATION_TOOLS.contains(&tool) {
        return Tier::Ask;
    }
    if READ_TOOLS.contains(&tool) || ADDITIVE_WRITE_TOOLS.contains(&tool) {
        return Tier::Allow;
    }
    // Untriaged tool — safe middle; see explicitly_classified_tools.
    Tier::Ask
}

#[cfg(test)]
#[path = "classify_tests.rs"]
mod tests;
