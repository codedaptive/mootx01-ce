//! `explicitly_classified_tools`: every tool name the tier tables triage.

use std::collections::HashSet;

use super::tier_tables::{ADDITIVE_WRITE_TOOLS, DESTRUCTIVE_TOOLS, MUTATION_TOOLS, READ_TOOLS};

/// Every tool name the `permissions` module has explicitly triaged into a tier: the read,
/// additive-write, mutation and destructive tables (`ALLOWED_MUTATION_TOOLS`
/// is a subset of the mutation table). Exposed so a test can assert this set
/// equals the REAL tool inventory (`aria_mcp::tool_list::build_tool_list`) —
/// a tool the classification tables have not been updated for must fail that
/// test, not silently fall through `classify`'s safe-middle default into
/// `ask` unnoticed.
pub fn explicitly_classified_tools() -> HashSet<&'static str> {
    READ_TOOLS
        .iter()
        .chain(ADDITIVE_WRITE_TOOLS.iter())
        .chain(MUTATION_TOOLS.iter())
        .chain(DESTRUCTIVE_TOOLS.iter())
        .copied()
        .collect()
}

#[cfg(test)]
#[path = "explicitly_classified_tools_tests.rs"]
mod tests;
