//! Fixtures for the permissions tests: a scratch directory and a seed-then-grant helper.

use crate::test_support::ScratchDir;

use super::grant_tiered;

pub(super) fn tmp(tag: &str) -> ScratchDir {
    let d = ScratchDir::new(&format!("mootx01-perm-{tag}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub(super) const DIRECT_SEARCH: &str = "mcp__mootx01__moot_memory_search";
pub(super) const PLUGIN_SEARCH: &str = "mcp__plugin_mootx01_memory__moot_memory_search";

/// Seed a settings.json with `seed`, run `grant_tiered`, and return the
/// three resulting tier lists. Every inheritance test has the same
/// shape — place one entry by hand, merge, inspect where the twin
/// landed — so the plumbing lives here rather than six times over.
pub(super) fn seed_and_grant(tag: &str, seed: serde_json::Value) -> (Vec<String>, Vec<String>, Vec<String>) {
    let dir = tmp(tag);
    let p = dir.join("settings.json");
    std::fs::write(&p, serde_json::to_string_pretty(&seed).unwrap()).unwrap();
    grant_tiered(&p).unwrap();
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let list = |k: &str| -> Vec<String> {
        v["permissions"][k]
            .as_array()
            .map(|a| a.iter().filter_map(|e| e.as_str().map(String::from)).collect())
            .unwrap_or_default()
    };
    let out = (list("allow"), list("ask"), list("deny"));
    out
}
