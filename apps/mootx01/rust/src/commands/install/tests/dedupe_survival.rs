// codechi:test rit
use super::super::*;
use super::support::*;
use crate::core::mcp_ownership;

/// Regression fixture: a plugin-owned client with a stale stdio-era package
/// on disk (`.mcp.json` with `command: mootx01, args: [serve]`). The client
/// must still reach the depth pass, which rematerializes the package and
/// refreshes the stranded cache.
///
/// This test drives the two calls that path makes: `dedupe_one` (must find
/// no competing direct entry to write) and `depth::apply(.., InstallDepth::Plugin, ..)`
/// (must rewrite the stale package to the current HTTP-shaped manifest and
/// invoke the stranded-cache CLI-update seam, since the plugin is installed).
#[test]
fn plugin_owned_client_with_stale_package_is_rematerialized_not_skipped() {
    let home = plugin_test_home("defect-a");
    let client = claude_code_client();
    write_installed_plugins(&home, "mootx01@mootx01");
    write_settings(&home, r#"{"enabledPlugins":{"mootx01@mootx01":true}}"#);
    assert!(
        mcp_ownership::owns_connection("mootx01@mootx01", &home),
        "fixture setup: plugin must be connection-owning"
    );

    // Seed a stale stdio-era package, from before the package moved to an
    // HTTP-shaped .mcp.json.
    let bundle = depth::InstallBundle::embedded();
    let host = bundle.host("claude-code").expect("claude-code must be in the embedded install map");
    let plugin_dir = depth::plugin_install_directory(host, &home);
    std::fs::create_dir_all(&plugin_dir).unwrap();
    let stale_mcp = serde_json::json!({
        "mcpServers": {"mootx01": {"command": "mootx01", "args": ["serve"]}}
    });
    std::fs::write(plugin_dir.join(".mcp.json"), stale_mcp.to_string()).unwrap();

    // Step 1 of run's plugin-owned branch: dedupe — no direct entry
    // exists to remove or retain, and none must be written.
    let outcome = dedupe_one(&client, &home, Location::Global).unwrap();
    assert!(
        matches!(outcome, merge::JsonOwnershipOutcome::NotPresent),
        "no prior direct entry in this fixture; expected NotPresent, got {outcome:?}"
    );

    // Step 2: the depth pass runs for this client too.
    let fake = FakeClaudeCliRunner::new();
    let result = depth::apply("claude-code", InstallDepth::Plugin, &home, false, &fake).unwrap();
    assert!(matches!(result, DepthOutcome::Plugin(_)), "expected DepthOutcome::Plugin, got {result:?}");

    let rewritten: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(plugin_dir.join(".mcp.json")).unwrap()).unwrap();
    assert_eq!(
        rewritten["mcpServers"][clients::PLUGIN_SERVER_NAME]["type"], "http",
        "the stale stdio manifest must have converged to the current HTTP-shaped entry; got: {rewritten}"
    );
    assert!(
        rewritten["mcpServers"][clients::PLUGIN_SERVER_NAME]["command"].is_null(),
        "the stale bare `command: mootx01` placeholder must be gone; got: {rewritten}"
    );

    // The stranded-cache refresh must have invoked the CLI-update seam,
    // since the plugin is already installed. The fixture's cache carries
    // no .mcp.json, so after the version-only update the refresh reads it
    // as stale and rebuilds it by reinstalling.
    let verbs: Vec<String> = fake.invoked.borrow().iter().map(|call| call[1].clone()).collect();
    assert_eq!(
        verbs,
        vec!["update".to_string(), "uninstall".to_string(), "install".to_string()],
        "rematerializing an already-installed plugin must invoke `claude plugin update`, then rebuild the manifest-less cache"
    );

    // No direct entry must exist — the plugin still owns the connection.
    assert!(
        read_direct_entry(&client, &home).is_none(),
        "a plugin-owned client must never gain a competing direct entry from the depth pass"
    );
}

#[test]
fn non_default_dev_rig_entry_survives_dedupe_untouched_and_named() {
    let home = plugin_test_home("nondefault");
    let client = claude_code_client();
    let config = client.config_path(&home).unwrap();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    // A dev-rig direct entry: our server name, but selecting another
    // estate with --db — the plugin-ownership rule's "not ours or
    // non-default".
    let dev_rig = serde_json::json!({
        "mcpServers": {
            "mootx01": {
                "command": "/Users/dev/build/mootx01",
                "args": ["serve", "--db", "rig-a"],
            }
        }
    });
    std::fs::write(&config, dev_rig.to_string()).unwrap();

    write_installed_plugins(&home, "mootx01@mootx01");
    let outcome = dedupe_one(&client, &home, Location::Global).unwrap();
    match outcome {
        merge::JsonOwnershipOutcome::RetainedForeign { reason, path } => {
            assert!(reason.contains("--db"));
            assert_eq!(path, config);
        }
        other => panic!("expected RetainedForeign, got {other:?}"),
    }
    let entry = read_direct_entry(&client, &home).unwrap();
    assert_eq!(entry["command"], "/Users/dev/build/mootx01");
    assert_eq!(entry["args"], serde_json::json!(["serve", "--db", "rig-a"]));
}

// Verification-pass addendum: classify's label alone is by-construction
// evidence; these round-trip a shape-mismatched entry through a REAL temp
// config file and the full dedupe_one/dedupe_direct_entry pass with
// plugin-present state, proving the file survives untouched.

#[test]
fn dedupe_round_trip_malformed_entry_survives() {
    let home = plugin_test_home("malformed");
    let client = claude_code_client();
    let config = client.config_path(&home).unwrap();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    let malformed = serde_json::json!({"mcpServers": {"mootx01": {}}});
    std::fs::write(&config, malformed.to_string()).unwrap();

    write_installed_plugins(&home, "mootx01@mootx01");
    let outcome = dedupe_one(&client, &home, Location::Global).unwrap();
    match outcome {
        merge::JsonOwnershipOutcome::RetainedForeign { .. } => {}
        other => panic!("expected RetainedForeign for a malformed {{}} entry, got {other:?}"),
    }
    let entry = read_direct_entry(&client, &home).unwrap();
    assert!(entry.as_object().unwrap().is_empty(), "the malformed entry must still be present, untouched");
}

#[test]
fn dedupe_round_trip_foreign_command_entry_survives() {
    let home = plugin_test_home("foreign-command");
    let client = claude_code_client();
    let config = client.config_path(&home).unwrap();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    let foreign = serde_json::json!({
        "mcpServers": {
            "mootx01": {
                "command": "/usr/bin/some-other-server",
                "args": ["--stdio"],
            }
        }
    });
    std::fs::write(&config, foreign.to_string()).unwrap();

    write_installed_plugins(&home, "mootx01@mootx01");
    let outcome = dedupe_one(&client, &home, Location::Global).unwrap();
    match outcome {
        merge::JsonOwnershipOutcome::RetainedForeign { .. } => {}
        other => panic!("expected RetainedForeign for a foreign command entry, got {other:?}"),
    }
    let entry = read_direct_entry(&client, &home).unwrap();
    assert_eq!(entry["command"], "/usr/bin/some-other-server");
    assert_eq!(entry["args"][0], "--stdio");
}
