//! `grant_tiered`: merge every tool into its tier, a placement under either namespace binding its twin.

use std::collections::HashMap;
use std::path::Path;

use crate::core::merge::MergeError;

use super::authorized_names_owned::authorized_names_owned;
use super::prefixes::{ALL_PREFIXES, ALL_READ_PREFIXES};
use super::read_settings::read_settings;
use super::write_settings::write_settings;
use super::{classify, Tier};

/// Merge every tool into its tier: `permissions.allow` / `.ask` / `.deny`
/// (the install DEFAULT). A tool the user already placed in ANY tier is
/// left exactly where it is — this function only ever ADDS, never moves an
/// entry that already exists. Writes BOTH namespace prefixes per tool.
///
/// **A placement under either namespace binds its twin.** `PREFIX` and
/// `PLUGIN_PREFIX` are two addresses for one capability, not two
/// capabilities. So an install that only ever wrote `PREFIX` gets its
/// missing `PLUGIN_PREFIX` twin added at the SIBLING'S tier, not at
/// `classify`'s default. Where the two namespaces disagree, the MOST
/// RESTRICTIVE tier found wins for the newly added entry only:
/// `Deny` > `Ask` > `Allow`. Only when neither namespace carries the tool
/// at all does `classify` decide.
///
/// Backfilling at the classifier default instead would bypass a user's
/// `deny`: someone who denies `mcp__mootx01__moot_memory_get` would get
/// `mcp__plugin_mootx01_memory__moot_memory_get` added to `allow` on the
/// next install or upgrade, because that exact string is "genuinely
/// absent". A user cannot place an entry for a namespace they have never
/// seen.
///
/// The sibling's tier is read from the settings file as it stands on
/// entry, which at every production call site is AFTER `migrate_tiers` has
/// run (`commands::install` and `commands::upgrade` run the two passes in
/// that order, as do the Swift twins), so inheritance reads a tier after any
/// `ask` entry has converged on the current default (`allow` and `deny`
/// entries keep their placement). The lookup is computed
/// once per tool, before either namespace entry is pushed, so the order in
/// which this run writes the two prefixes cannot change the result.
///
/// Mirrors `PermissionsWriter.mergeTiered`, including
/// the conflict rule. Returns (allow, ask, deny) counts added (both
/// namespaces combined).
pub fn grant_tiered(settings_path: &Path) -> Result<(usize, usize, usize), MergeError> {
    let mut root = read_settings(settings_path)?;
    let obj = root.as_object_mut().expect("root object");
    let perms = obj
        .entry("permissions")
        .or_insert_with(|| serde_json::json!({}));
    if !perms.is_object() {
        return Err(MergeError::MalformedConfig {
            path: settings_path.to_path_buf(),
            detail: "'permissions' exists but is not an object; refusing to overwrite it.".into(),
        });
    }
    let perms = perms.as_object_mut().unwrap();
    for key in ["allow", "ask", "deny"] {
        let list = perms.entry(key).or_insert_with(|| serde_json::json!([]));
        if !list.is_array() {
            return Err(MergeError::MalformedConfig {
                path: settings_path.to_path_buf(),
                detail: format!(
                    "'permissions.{key}' exists but is not an array; refusing to overwrite it."
                ),
            });
        }
    }

    // The user's existing placement (any tier) wins over our default — and
    // WHERE each existing entry sits is load-bearing, not merely whether it
    // exists, because an absent entry inherits its twin's tier. An entry
    // cannot legitimately appear in more than one tier (this function never
    // duplicates); if it somehow does, the first tier found wins, matching
    // `migrate_tiers`' reverse index.
    let mut existing_tier: HashMap<String, Tier> = HashMap::new();
    for (tier, key) in [(Tier::Allow, "allow"), (Tier::Ask, "ask"), (Tier::Deny, "deny")] {
        for v in perms[key].as_array().unwrap() {
            if let Some(s) = v.as_str() {
                existing_tier.entry(s.to_string()).or_insert(tier);
            }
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
    // Defensive floor: mirrors Swift authorizedToolNames in mergeTiered.
    let names = authorized_names_owned(raw_names);

    let mut added = (0usize, 0usize, 0usize);
    for name in names {
        // Computed from the pre-existing state, once per tool and before
        // either entry is pushed. Scanning every READ prefix (current
        // namespaces plus the legacy plugin prefix) rather than only "the
        // other one" is equivalent here and stays correct if a third
        // namespace is ever added: a prefix whose entry is absent
        // contributes nothing, and one whose entry is present is exactly a
        // sibling to inherit from. `max` is most-restrictive-wins — see
        // `Tier`'s variant-order note. The legacy prefix is read-only here —
        // it can supply an inherited tier but is never a write target in
        // the loop below, which iterates `ALL_PREFIXES` only.
        let inherited = ALL_READ_PREFIXES
            .iter()
            .filter_map(|p| existing_tier.get(&format!("{p}{name}")).copied())
            .max();
        let tier = inherited.unwrap_or_else(|| classify(&name));
        for prefix in ALL_PREFIXES {
            let entry = format!("{prefix}{name}");
            if existing_tier.contains_key(&entry) {
                continue;
            }
            let (key, slot) = match tier {
                Tier::Allow => ("allow", &mut added.0),
                Tier::Ask => ("ask", &mut added.1),
                Tier::Deny => ("deny", &mut added.2),
            };
            perms[key]
                .as_array_mut()
                .unwrap()
                .push(serde_json::Value::String(entry));
            *slot += 1;
        }
    }

    if added != (0, 0, 0) {
        write_settings(settings_path, &root)?;
    }
    Ok(added)
}

#[cfg(test)]
#[path = "grant_tiered_tests.rs"]
mod tests;
