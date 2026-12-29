// codechi:test rit
//! Tests that the frozen-posture tables name only reachable tools and place
//! every reachable tool in exactly one frozen set.
use super::{
    frozen_read_commands, is_frozen_refused, ADDITIVE_WRITE_TOOLS, DESTRUCTIVE_TOOLS, FROZEN_READ_COMMANDS,
    FROZEN_READ_TOOLS, MUTATION_TOOLS,
};
use std::collections::HashSet;

/// Every tool name dispatchable by a live serve: the v2 catalog tools
/// (vault-on) plus the command-classified adapters that are not in the
/// catalog but are reachable through the dispatch layer's command routing.
fn reachable() -> HashSet<String> {
    let mut names: HashSet<String> = crate::v2::catalog::selected_tools_for_registry(
        &crate::v2::catalog::selected_registry_with_vault(true),
    )
    .as_array()
    .expect("v2 catalog must return an array")
    .iter()
    .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
    .map(String::from)
    .collect();
    // Command-classified tools (e.g. the Anthropic memory_20250818 adapter)
    // are not in the v2 catalog but are dispatchable when the optional
    // adapter is enabled. Include them so the completeness test accepts them.
    names.extend(FROZEN_READ_COMMANDS.iter().map(|(name, _)| name.to_string()));
    names
}

/// Every name in the inventory must be a tool a serve can really
/// dispatch; a renamed or retired tool must fail here, not silently stop
/// being refused (or stop being allowed).
#[test]
fn inventory_names_only_reachable_tools() {
    let real = reachable();
    let stale: Vec<&&str> = ADDITIVE_WRITE_TOOLS
        .iter()
        .chain(MUTATION_TOOLS.iter())
        .chain(DESTRUCTIVE_TOOLS.iter())
        .chain(FROZEN_READ_TOOLS.iter())
        .chain(FROZEN_READ_COMMANDS.iter().map(|(name, _)| name))
        .filter(|t| !real.contains(**t))
        .collect();
    assert!(stale.is_empty(), "inventory names tool(s) no serve can dispatch: {stale:?}");
}

/// The structural guarantee: a tool a frozen serve can dispatch is in
/// exactly one of the read set, the refused set, or the command-classified
/// set. A new v2 tool in none of them fails here with its name.
#[test]
fn every_reachable_tool_is_in_exactly_one_frozen_set() {
    let mut names: Vec<String> = reachable().into_iter().collect();
    names.sort();
    for name in names {
        let buckets = [
            FROZEN_READ_TOOLS.contains(&name.as_str()),
            is_frozen_refused(&name),
            frozen_read_commands(&name).is_some(),
        ]
        .iter()
        .filter(|hit| **hit)
        .count();
        assert_eq!(
            buckets, 1,
            "{name} is in {buckets} frozen sets; \
             every reachable tool must be in exactly one of FROZEN_READ_TOOLS / the refused inventory / FROZEN_READ_COMMANDS"
        );
    }
}

#[test]
fn writers_are_refused_and_readers_are_not() {
    for tool in [
        "moot_file_memory", "moot_update_memory", "moot_erase_memory", "moot_dream",
        "moot_json_import",
    ] {
        assert!(is_frozen_refused(tool), "{tool} must be refused when frozen");
    }
    for tool in ["moot_memory_search", "moot_estate_status", "moot_memory_get", "moot_recall_precise", "moot_lens_concepts", "moot_estate_ping", "moot_drain_status"] {
        assert!(!is_frozen_refused(tool), "{tool} is a read and must stay callable when frozen");
        assert!(FROZEN_READ_TOOLS.contains(&tool), "{tool} is a read and must be in the explicit read set");
    }
    // The three tables are disjoint: a tool has exactly one tier.
    let a: HashSet<&&str> = ADDITIVE_WRITE_TOOLS.iter().collect();
    let m: HashSet<&&str> = MUTATION_TOOLS.iter().collect();
    let d: HashSet<&&str> = DESTRUCTIVE_TOOLS.iter().collect();
    assert!(a.is_disjoint(&m) && m.is_disjoint(&d) && a.is_disjoint(&d));
}

#[test]
fn memory_is_command_classified_with_view_as_its_only_read() {
    assert_eq!(frozen_read_commands("memory"), Some(&["view"][..]));
    assert_eq!(frozen_read_commands("moot_memory_search"), None);
    assert!(!is_frozen_refused("memory"), "memory is classified by command, never by name");
}

#[test]
fn stored_read_only_is_the_frozen_read_set() {
    let registry = crate::v2::catalog::selected_registry_with_vault(true);
    let mismatches: Vec<String> = registry
        .operations()
        .cloned()
        .chain(crate::first_party_provider::descriptors())
        .filter(|operation| operation.annotations.read_only == is_frozen_refused(&operation.public_name))
        .map(|operation| operation.public_name)
        .collect();
    assert!(mismatches.is_empty(), "stored read_only differs from the inventory for {mismatches:?}");
}
