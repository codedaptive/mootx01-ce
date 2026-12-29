// codechi:test rit
use super::*;
use crate::core::clients;
use crate::core::depth::write_skill::write_skill;
use crate::core::depth::test_support::{join_rel, server_maps, staged_bundle_json, tmp_home, URL_KEYS};

/// No embedded Codex lifecycle hook command may resolve `mootx01` via
/// bare PATH order (hooks fire automatically on
/// Codex lifecycle events, so a bare name hands code execution to any
/// attacker-controlled directory earlier in PATH). `mootx01 install`
/// materializes the packages map compiled in above (INSTALL_BUNDLE_JSON,
/// include_str!) — this guards the carrier the Rust port actually ships,
/// parsed via serde_json, never substring-matched. A bare token is any
/// token delimited by whitespace, shell separators (`;&|()`), quote
/// characters, or backticks that equals `mootx01` with no `/` — so
/// `exec mootx01 …`, `env mootx01 …`, `sh -c 'mootx01 …'`, and both
/// command-substitution forms are all caught, not just a bare head
/// token. Keep the three token rules in sync across both ports and the packager
/// guard in the maintainer tooling.
#[test]
fn embedded_codex_hook_commands_never_resolve_via_bare_path() {
    fn hook_commands(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(map) => {
                if map.get("type").and_then(|t| t.as_str()) == Some("command") {
                    if let Some(cmd) = map.get("command").and_then(|c| c.as_str()) {
                        out.push(cmd.to_string());
                    }
                }
                for val in map.values() {
                    hook_commands(val, out);
                }
            }
            serde_json::Value::Array(arr) => {
                for val in arr {
                    hook_commands(val, out);
                }
            }
            _ => {}
        }
    }

    let bundle = InstallBundle::embedded();
    let wiring = bundle
        .packages
        .get("codex/.codex/hooks.json")
        .expect("embedded codex package carries no .codex/hooks.json — bundle shape changed?");
    let root: serde_json::Value = serde_json::from_str(wiring)
        .expect("embedded codex hooks wiring is not valid JSON");

    let mut commands = Vec::new();
    hook_commands(&root, &mut commands);
    assert!(
        !commands.is_empty(),
        "embedded codex hooks wiring carries no commands — wiring shape changed?"
    );

    for cmd in &commands {
        let bare = cmd
            .split(|c: char| c.is_whitespace() || ";&|()'\"`".contains(c))
            .any(|token| token == "mootx01");
        assert!(
            !bare,
            "embedded codex hooks wiring resolves mootx01 via bare PATH: {cmd}"
        );
    }
}

#[test]
fn embedded_bundle_decodes() {
    let b = InstallBundle::embedded();
    assert!(b.skill_markdown.contains("name: mootx01-memory"));
    assert_eq!(b.aria_version, InstallBundle::selected_aria_version());
    assert!(b.aria_bundle_identity.starts_with(&format!("mootx01/{}/", b.aria_version)));
    assert_eq!(b.host_count(), 10); // ten install-map hosts
    assert!(b.host("claude-code").is_some());
    // MCP-only clients have no matrix row.
    assert!(b.host("claude-desktop").is_none());
    assert!(b.host("continue").is_none());
    assert!(b.host("kiro").is_none());
}

#[test]
fn v2_embedded_bundle_identity_matches_registry() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors().nth(3).expect("repository root from apps/mootx01/rust");
    let registry: serde_json::Value = serde_json::from_slice(&std::fs::read(
        root.join("packages/kits/AriaMcpKit/Registry/aria-v2-selected-release.json")
    ).expect("read selected ARIA release artifact")).expect("decode selected ARIA release artifact");
    let catalog_identity = registry["catalogIdentity"].as_str().expect("catalog identity");
    let bundle = InstallBundle::embedded();
    assert_eq!(registry["ariaVersion"], "v2");
    assert_eq!(bundle.aria_version, "v2");
    assert_eq!(bundle.aria_bundle_identity, format!("mootx01/v2/{catalog_identity}"));
}

#[test]
fn plugin_ceiling_by_family() {
    let b = InstallBundle::embedded();
    for id in ["claude-code", "cursor", "codex", "gemini-cli", "antigravity"] {
        assert!(b.host(id).unwrap().supports_plugin(), "{id} should support plugin");
        assert!(!b.package_files(id).is_empty(), "{id} should have a package");
    }
    for id in ["opencode", "cline", "hermes"] {
        assert!(!b.host(id).unwrap().supports_plugin(), "{id} should ceil at skills");
    }
    // Package SKILL.md is byte-identical to the canonical skill (§0.4).
    assert_eq!(
        b.package_files("claude-code")
            .get("skills/mootx01-memory/SKILL.md")
            .map(String::as_str),
        Some(b.skill_markdown_for_host("claude-code"))
    );
}

#[test]
fn staged_bundle_selects_host_payload_and_writes_fixture_home() {
    let staged = InstallBundle::from_json(&staged_bundle_json(InstallBundle::selected_aria_version())).unwrap();
    assert_eq!(staged.aria_bundle_identity, "mootx01/fixture/selected");
    assert_eq!(staged.skill_markdown_for_host("codex"), "codex teaching");
    assert_eq!(staged.skill_markdown_for_host("unknown"), "shared teaching");

    let home = tmp_home("staged-host-payload");
    let host = staged.host("codex").unwrap();
    write_skill(host, &staged, &home).unwrap();
    let written = std::fs::read_to_string(join_rel(&home, ".codex/skills/mootx01-memory/SKILL.md")).unwrap();
    assert_eq!(written, "codex teaching");
}

#[test]
fn staged_bundle_rejects_unselected_release() {
    let other = if InstallBundle::selected_aria_version() == "v1" { "v2" } else { "v1" };
    assert!(InstallBundle::from_json(&staged_bundle_json(other)).is_err());
}

// ---- generation-boundary shape contract -------------------------------
//
// The plugin entry's shape asserted directly against the embedded bundle,
// before any install machinery runs.
//
// Why here: a key rename in the generated package once showed up three
// layers downstream, as "type is not http" in install-boundary tests. The
// symptom described the wrong defect (the entry was HTTP-shaped; its key had
// moved). Nothing asserted the contract where the contract is produced.


/// The contract, stated once at the boundary that produces it: every
/// plugin-capable host's generated MCP manifest files exactly one server,
/// under `clients::PLUGIN_SERVER_NAME`, and that entry is HTTP-shaped — it
/// points at the resident daemon over HTTP and carries neither a `command`
/// (the stdio proxy-bridge shape, which is not used here because an HTTP entry
/// lets concurrent clients share one daemon) nor an `env` (client-side
/// env on an HTTP entry is inert — nothing reads it).
#[test]
fn plugin_package_entries_are_http_shaped() {
    // Length note: this runs long on purpose and does not split. The
    // contract is "every plugin-capable host, every MCP manifest it
    // ships" — so the host loop, the per-file assertions, and the
    // closing coverage count are one indivisible statement. Extracting
    // the loop body into a per-file helper would let the count-guard
    // drift away from the assertions it certifies, which is the precise
    // failure this suite exists to prevent.
    //
    // Key split: the Claude Code plugin registers its server
    // under PLUGIN_SERVER_NAME ("memory"), giving tools the
    // mcp__plugin_mootx01_memory__ prefix. Every other manifestBundle host
    // is a direct install and keeps SERVER_NAME ("mootx01").
    let bundle = InstallBundle::embedded();
    let mut hosts: Vec<&str> = bundle.plugin_capable_hosts().map(|h| h.id.as_str()).collect();
    hosts.sort_unstable();

    // Guard the guard: this test is worthless if the iteration silently
    // covers nothing — the exact failure mode it exists to catch.
    assert!(!hosts.is_empty(), "the embedded bundle must declare plugin-capable hosts");

    let mut checked = 0usize;
    for host_id in &hosts {
        let maps = server_maps(host_id);
        assert!(
            !maps.is_empty(),
            "{host_id} is plugin-capable but its package declares no MCP server map"
        );

        // claude-code's plugin package registers under PLUGIN_SERVER_NAME ("memory");
        // every other manifestBundle host is a direct install and uses SERVER_NAME ("mootx01").
        let expected_key = if *host_id == "claude-code" {
            clients::PLUGIN_SERVER_NAME
        } else {
            clients::SERVER_NAME
        };

        for (rel, map_key, servers) in maps {
            let at = format!("{host_id}/{rel} [{map_key}]");
            let keys: Vec<&str> = servers.keys().map(|k| k.as_str()).collect();
            assert_eq!(
                keys,
                vec![expected_key],
                "{at}: must declare exactly the expected server key '{expected_key}'"
            );

            let entry = servers
                .get(expected_key)
                .and_then(|v| v.as_object())
                .unwrap_or_else(|| panic!("{at}: no object entry under the expected server key"));

            assert!(
                URL_KEYS.iter().any(|k| entry.contains_key(*k)),
                "{at}: an HTTP-shaped entry must carry a url; got {:?}",
                entry.keys().collect::<Vec<_>>()
            );
            assert!(
                !entry.contains_key("command"),
                "{at}: HTTP-shaped entries must never carry a command — that is the stdio proxy-bridge shape"
            );
            assert!(
                !entry.contains_key("env"),
                "{at}: HTTP-shaped entries must never carry an env block — it is inert"
            );

            // Hosts whose schema takes a transport discriminator must say
            // `http`; hosts whose schema has no `type` field omit it. Any
            // other value means the entry is not HTTP-shaped at all.
            if let Some(ty) = entry.get("type") {
                assert_eq!(ty, "http", "{at}: transport must be http");
            }

            checked += 1;
        }
    }

    assert_eq!(
        checked,
        hosts.len(),
        "expected exactly one MCP manifest per plugin-capable host"
    );
}

/// The constant the installer reads must be the key the packager writes for
/// the Claude Code plugin package specifically. `PLUGIN_SERVER_NAME` mirrors
/// generated data; this keeps the mirror honest.
///
/// Only the claude-code package is checked here because claude-code is the
/// only host whose plugin package uses PLUGIN_SERVER_NAME ("memory"). Direct-
/// install packages for other hosts use SERVER_NAME ("mootx01") and are
/// covered by `plugin_package_entries_are_http_shaped`.
#[test]
fn plugin_server_name_matches_generated_packages() {
    let mut emitted: Vec<String> = server_maps("claude-code")
        .into_iter()
        .flat_map(|(_, _, servers)| servers.keys().cloned().collect::<Vec<_>>())
        .collect();
    emitted.sort_unstable();
    emitted.dedup();
    assert_eq!(
        emitted,
        vec![clients::PLUGIN_SERVER_NAME.to_string()],
        "the generated claude-code package is the authority for the plugin server key; \
             PLUGIN_SERVER_NAME is '{}' but the claude-code package emits {emitted:?}",
        clients::PLUGIN_SERVER_NAME
    );
}

/// The plugin and direct server keys are intentionally distinct: the plugin
/// registers under `"memory"` (prefix `mcp__plugin_mootx01_memory__`) while
/// direct installs continue to use `"mootx01"` (prefix `mcp__mootx01__`).
#[test]
fn plugin_and_direct_server_keys_are_distinct() {
    assert_ne!(clients::PLUGIN_SERVER_NAME, clients::SERVER_NAME);
    assert_eq!(clients::PLUGIN_SERVER_NAME, "memory");
    assert_eq!(clients::SERVER_NAME, "mootx01");
}
