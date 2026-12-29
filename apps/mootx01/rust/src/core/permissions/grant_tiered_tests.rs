// codechi:test rit
use super::*;
use crate::core::permissions::retired_tool_names::RETIRED_TOOL_NAMES;
use crate::core::permissions::test_support::{seed_and_grant, tmp, DIRECT_SEARCH, PLUGIN_SEARCH};

// ------------------------------------------------------------------
// Retired names are filtered on the tiered-writer paths
// ------------------------------------------------------------------

#[test]
fn grant_tiered_does_not_emit_retired_names() {
    // Absence check over the tiered-write output: grant_tiered (the default
    // install path, mirroring Swift mergeTiered) must not emit any retired
    // name in any tier under either prefix. This is not a gate on the filter
    // itself — it asserts the end state of the live projection, not the
    // mechanism. The test that gates the filter (retired-name-in / absent-out)
    // is `authorized_names_owned_filters_retired_and_keeps_ordinary`.
    //
    // grant_tiered is the default install path (mirrors Swift mergeTiered).
    // Its output must not contain any retired name under either prefix,
    // while ordinary names still land in their classifier-assigned tiers.
    let dir = tmp("grant-tiered-retired");
    let p = dir.join("settings.json");
    grant_tiered(&p).unwrap();

    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    for tier_key in ["allow", "ask", "deny"] {
        let list = v["permissions"][tier_key].as_array().cloned().unwrap_or_default();
        for retired in RETIRED_TOOL_NAMES {
            for prefix in ALL_PREFIXES {
                let banned = format!("{prefix}{retired}");
                assert!(
                    !list.contains(&serde_json::Value::String(banned.clone())),
                    "grant_tiered must not emit {banned} in {tier_key}"
                );
            }
        }
    }
    // Ordinary name must still land somewhere.
    let ordinary = "moot_memory_get";
    let all_entries: Vec<String> = ["allow", "ask", "deny"]
        .iter()
        .flat_map(|k| {
            v["permissions"][k]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|e| e.as_str().map(String::from))
        })
        .collect();
    assert!(
        all_entries.iter().any(|e| e.contains(ordinary)),
        "ordinary tool {ordinary} must appear in some tier after grant_tiered"
    );
}

#[test]
fn grant_tiered_writes_both_namespace_prefixes() {
    let dir = tmp("grant-tiered-both-ns");
    let p = dir.join("settings.json");
    let (a, k, d) = grant_tiered(&p).unwrap();
    assert!(a > 0 && k > 0 && d > 0);
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let allow: Vec<&str> = v["permissions"]["allow"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap())
        .collect();
    let deny: Vec<&str> = v["permissions"]["deny"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap())
        .collect();
    assert!(allow.contains(&"mcp__mootx01__moot_memory_search"));
    assert!(allow.contains(&"mcp__plugin_mootx01_memory__moot_memory_search"));
    assert!(deny.contains(&"mcp__mootx01__moot_erase_memory"));
    assert!(deny.contains(&"mcp__plugin_mootx01_memory__moot_erase_memory"));
    let ask = v["permissions"]["ask"].as_array().unwrap();
    for prefix in ["mcp__mootx01__", "mcp__plugin_mootx01_memory__"] {
        for tool in [
            "moot_confirm_memory", "moot_move_memory", "moot_retire_fact",
            "moot_update_memory", "moot_withdraw_memory",
        ] {
            let entry = format!("{prefix}{tool}");
            assert!(allow.contains(&entry.as_str()), "missing allow: {entry}");
            assert!(!ask.iter().any(|value| value == &entry), "unexpected ask: {entry}");
        }
    }
}

// -----------------------------------------------------------------
// A placement under either namespace binds its twin.
//
// Matching entries by exact string and backfilling each prefix
// independently would let a user who denies a tool under the namespace
// they can see get the other namespace's twin added to `allow` on the
// next install or upgrade.
// These pin the rule that prevents it. `moot_memory_search` is the subject throughout: it is
// a real tool on the live surface and classifies `Allow`, so a user
// `deny` on it is maximally visible if inheritance fails.
// -----------------------------------------------------------------

#[test]
fn grant_tiered_deny_under_direct_namespace_binds_absent_plugin_twin() {
    // The user denied the tool under the only namespace they have ever
    // seen. Backfilling the plugin twin at the classifier default would
    // put the SAME capability in `allow` — the bypass under test.
    let (allow, _ask, deny) = seed_and_grant(
        "grant-tiered-deny-binds-twin",
        serde_json::json!({ "permissions": { "deny": [DIRECT_SEARCH] } }),
    );
    assert!(
        deny.iter().any(|e| e == DIRECT_SEARCH),
        "the user's deny must survive untouched"
    );
    assert!(
        deny.iter().any(|e| e == PLUGIN_SEARCH),
        "the absent plugin twin must inherit deny — a user cannot place an entry for a namespace they have never seen"
    );
    assert!(
        !allow.iter().any(|e| e == PLUGIN_SEARCH),
        "the denied capability must not reappear in allow under the sibling namespace"
    );
}

#[test]
fn grant_tiered_ask_under_direct_namespace_binds_absent_plugin_twin() {
    // Same shape, one tier looser: an `ask` the user set is still a
    // decision about the capability, not about a string.
    let (allow, ask, _deny) = seed_and_grant(
        "grant-tiered-ask-binds-twin",
        serde_json::json!({ "permissions": { "ask": [DIRECT_SEARCH] } }),
    );
    assert!(ask.iter().any(|e| e == DIRECT_SEARCH), "the user's ask must survive untouched");
    assert!(ask.iter().any(|e| e == PLUGIN_SEARCH), "the absent plugin twin must inherit ask");
    assert!(
        !allow.iter().any(|e| e == PLUGIN_SEARCH),
        "must not take classify's allow default"
    );
}

#[test]
fn grant_tiered_plugin_deny_binds_absent_direct_twin() {
    // The mirror image. Neither prefix is privileged — whichever one
    // carries the user's decision is the one the other inherits from.
    let (allow, _ask, deny) = seed_and_grant(
        "grant-tiered-plugin-deny-binds-twin",
        serde_json::json!({ "permissions": { "deny": [PLUGIN_SEARCH] } }),
    );
    assert!(deny.iter().any(|e| e == PLUGIN_SEARCH), "the user's deny must survive untouched");
    assert!(deny.iter().any(|e| e == DIRECT_SEARCH), "the absent direct twin must inherit deny");
    assert!(
        !allow.iter().any(|e| e == DIRECT_SEARCH),
        "must not take classify's allow default"
    );
}

#[test]
fn grant_tiered_legacy_plugin_deny_binds_absent_current_plugin_twin() {
    // The user denied the tool under the legacy plugin prefix,
    // and separately allowed it under the direct namespace (an install
    // predating the rename, migrated forward but never re-tiered under
    // the legacy prefix). Reading only ALL_PREFIXES for inheritance
    // ignores the legacy deny entirely and lets the current plugin twin
    // inherit the direct namespace's `allow` — silently dropping the
    // user's explicit deny. The legacy entry itself is never rewritten;
    // only the current plugin prefix inherits from it.
    const LEGACY_SEARCH: &str = "mcp__plugin_mootx01_mootx01__moot_memory_search";
    let (allow, _ask, deny) = seed_and_grant(
        "grant-tiered-legacy-deny-binds-twin",
        serde_json::json!({
            "permissions": { "allow": [DIRECT_SEARCH], "deny": [LEGACY_SEARCH] }
        }),
    );
    assert!(
        deny.iter().any(|e| e == PLUGIN_SEARCH),
        "the current plugin twin must inherit deny from the legacy prefix, not allow from the direct namespace"
    );
    assert!(
        !allow.iter().any(|e| e == PLUGIN_SEARCH),
        "the legacy deny must not be bypassed by the direct namespace's allow"
    );
}

#[test]
fn grant_tiered_never_moves_disagreeing_siblings() {
    // One namespace allowed, the other denied. With both entries present
    // there is nothing left to add for this tool, so the observable
    // guarantee is that grant_tiered MOVES NEITHER — inheritance decides
    // the tier of new entries only and is never a licence to re-tier an
    // existing one (that is migrate_tiers' job, and deny is sacred
    // there). The most-restrictive tie-break itself is unreachable while
    // there are exactly two namespaces: a disagreement implies both
    // entries exist, so no entry is added to apply it to. It is
    // defensive, and becomes observable only if a third prefix is added.
    let (allow, ask, deny) = seed_and_grant(
        "grant-tiered-disagreeing-siblings",
        serde_json::json!({
            "permissions": { "allow": [DIRECT_SEARCH], "deny": [PLUGIN_SEARCH] }
        }),
    );
    assert!(allow.iter().any(|e| e == DIRECT_SEARCH), "the user's allow must stay put");
    assert!(deny.iter().any(|e| e == PLUGIN_SEARCH), "the user's deny must stay put");
    assert!(
        !deny.iter().any(|e| e == DIRECT_SEARCH),
        "the allowed entry must not be duplicated into deny"
    );
    assert!(
        !allow.iter().any(|e| e == PLUGIN_SEARCH),
        "the denied entry must not be duplicated into allow"
    );
    assert!(!ask.iter().any(|e| e == DIRECT_SEARCH || e == PLUGIN_SEARCH));
}

#[test]
fn grant_tiered_inheritance_is_idempotent() {
    let dir = tmp("grant-tiered-inherit-idempotent");
    let p = dir.join("settings.json");
    std::fs::write(
        &p,
        serde_json::to_string_pretty(
            &serde_json::json!({ "permissions": { "deny": [DIRECT_SEARCH] } }),
        )
        .unwrap(),
    )
    .unwrap();

    grant_tiered(&p).unwrap();
    let first = std::fs::read_to_string(&p).unwrap();

    let second_added = grant_tiered(&p).unwrap();
    assert_eq!(second_added, (0, 0, 0), "a second run must add nothing");
    assert_eq!(
        first,
        std::fs::read_to_string(&p).unwrap(),
        "settings.json must be byte-identical across runs"
    );
}
