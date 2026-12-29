//! `migrate_tiers`: move existing `ask` entries of ours onto `classify`'s current default.

use std::collections::HashMap;
use std::path::Path;

use crate::core::merge::MergeError;
use crate::core::permissions_migration_target::migration_target;

use super::authorized_names_owned::authorized_names_owned;
use super::prefixes::ALL_PREFIXES;
use super::read_settings::read_settings;
use super::write_settings::write_settings;
use super::{classify, Tier};

/// Move existing `ask` entries for OUR tools onto `classify`'s current
/// default when it differs — the migration pass that lets an install from
/// before a tiering change converge, instead of fossilizing whatever tiering
/// shipped at install time. `grant_tiered` alone cannot do this: it only
/// ADDS an entry when none of the three tiers already contain it.
///
/// Two hard rules, both non-negotiable:
///   1. **Only `ask` moves** (`migration_target`). An entry in `ask` moves
///      to `classify`'s current tier when that differs. An entry in `allow`
///      or `deny`, whether the user put it there or an earlier install did,
///      is never moved, whatever `classify` says now: a migration never
///      tightens an existing allow grant and never loosens a deny, because
///      that placement outranks a later default.
///   2. **Foreign entries are untouched.** An entry for a tool NOT in the
///      live tool inventory is never inspected or moved — this loop only
///      ever builds candidate keys from tools `aria_mcp::tool_list::build_tool_list`
///      returns, under our own two prefixes.
///
/// Never CREATES an entry that doesn't already exist in some tier — that
/// remains `grant_tiered`'s job. Callers should run this BEFORE
/// `grant_tiered` so the two passes compose. Returns the number of entries
/// moved into a different tier.
pub fn migrate_tiers(settings_path: &Path) -> Result<usize, MergeError> {
    let mut root = read_settings(settings_path)?;
    let Some(perms) = root.get("permissions").and_then(|p| p.as_object()) else {
        return Ok(0);
    };
    let mut lists: std::collections::HashMap<&'static str, Vec<String>> =
        std::collections::HashMap::new();
    for key in ["allow", "ask", "deny"] {
        let list = perms
            .get(key)
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        lists.insert(key, list);
    }

    // Reverse index: entry string -> the tier currently holding it.
    let mut current_tier: HashMap<String, Tier> = HashMap::new();
    for tier in [Tier::Allow, Tier::Ask, Tier::Deny] {
        for entry in &lists[tier_key(tier)] {
            current_tier.entry(entry.clone()).or_insert(tier);
        }
    }

    let list = aria_mcp::tool_list::build_tool_list();
    let raw_names: Vec<String> = list
        .as_array()
        .map(|tools| {
            tools
                .iter()
                .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    // Defensive floor: mirrors Swift authorizedToolNames in migrateTiers.
    let names = authorized_names_owned(raw_names);

    let mut moved = 0;
    for name in &names {
        let classified = classify(name);
        for prefix in ALL_PREFIXES {
            let entry = format!("{prefix}{name}");
            // Rule 1: absent entries are grant_tiered's job; allow and deny
            // entries stay where they are. An ask entry converges onto the
            // shipped tier: ask→allow happens only for allow-class tools
            // (reads, additive writes and ALLOWED_MUTATION_TOOLS); any other
            // mutation or destructive tool classifies as ask or deny, so its
            // ask is never loosened.
            let Some(&existing) = current_tier.get(&entry) else { continue };
            let Some(target) = migration_target(existing, classified) else { continue };
            lists.get_mut(tier_key(existing)).unwrap().retain(|e| e != &entry);
            lists.get_mut(tier_key(target)).unwrap().push(entry.clone());
            current_tier.insert(entry, target);
            moved += 1;
        }
    }

    if moved == 0 {
        return Ok(0);
    }
    let obj = root.as_object_mut().expect("root object");
    let perms = obj.get_mut("permissions").unwrap().as_object_mut().unwrap();
    for key in ["allow", "ask", "deny"] {
        perms.insert(
            key.to_string(),
            serde_json::Value::Array(
                lists[key].iter().cloned().map(serde_json::Value::String).collect(),
            ),
        );
    }
    write_settings(settings_path, &root)?;
    Ok(moved)
}

/// The `permissions` key that holds `tier`'s entries.
fn tier_key(tier: Tier) -> &'static str {
    match tier {
        Tier::Allow => "allow",
        Tier::Ask => "ask",
        Tier::Deny => "deny",
    }
}

#[cfg(test)]
#[path = "migrate_tiers_tests.rs"]
mod tests;
