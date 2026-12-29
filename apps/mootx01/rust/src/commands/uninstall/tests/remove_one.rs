// codechi:test rit
use super::super::*;
use crate::core::clients::SERVER_NAME;
use crate::core::clients;
use crate::core::merge;
use crate::test_support::ScratchDir;

/// The single "codex" entry: remove_one returns true when the table
/// is present and false when already gone (idempotent / safe second call).
#[test]
fn codex_remove_one_round_trip() {
    let home = ScratchDir::new("mootx01-codex-remove");
    std::fs::create_dir_all(&home).unwrap();

    let reg = clients::supported();
    let codex = reg.iter().find(|c| c.id == "codex").unwrap().clone();

    let config_path = codex.config_path(&home).unwrap();
    std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();
    merge::merge_into_toml_config(
        &config_path,
        &codex,
        SERVER_NAME,
        "/usr/local/bin/mootx01",
        "http://127.0.0.1:4242",
    )
    .unwrap();

    // First removal: entry is present → Ok(true).
    assert_eq!(
        remove_one(&codex, &home, None).unwrap(),
        true,
        "first remove must find and remove the entry"
    );
    // Second removal on the now-empty file: Ok(false) — already gone.
    assert_eq!(
        remove_one(&codex, &home, None).unwrap(),
        false,
        "second remove on already-cleaned file must return false"
    );
}

// uninstall must not silently remove a non-default (dev-rig)
// entry — it is reported and left untouched. An ours-default entry is
// still removed (regression guard).

#[test]
fn uninstall_retains_non_default_entry_and_reports_it() {
    let home = ScratchDir::new("mootx01-uninstall-nondefault");
    std::fs::create_dir_all(&home).unwrap();

    let reg = clients::supported();
    let claude = reg.iter().find(|c| c.id == "claude-code").unwrap().clone();
    let config = claude.config_path(&home).unwrap();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    let dev_rig = serde_json::json!({
        "mcpServers": {
            "mootx01": {
                "command": "/Users/dev/build/mootx01",
                "args": ["serve", "--db=rig-a"],
            }
        }
    });
    std::fs::write(&config, dev_rig.to_string()).unwrap();

    // remove_one aggregates to false (nothing "removed") but must not
    // touch the file's content.
    assert_eq!(remove_one(&claude, &home, None).unwrap(), false);
    let bytes = std::fs::read(&config).unwrap();
    let root: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        root["mcpServers"]["mootx01"]["args"],
        serde_json::json!(["serve", "--db=rig-a"]),
        "non-default entry must survive uninstall untouched"
    );
}

#[test]
fn uninstall_removes_ours_default_entry_as_before() {
    let home = ScratchDir::new("mootx01-uninstall-oursdefault");
    std::fs::create_dir_all(&home).unwrap();

    let reg = clients::supported();
    let claude = reg.iter().find(|c| c.id == "claude-code").unwrap().clone();
    let config = claude.config_path(&home).unwrap();
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    merge::merge_into_json_config(
        &config,
        claude.json_servers_key(),
        SERVER_NAME,
        merge::entry_for(&claude, "/usr/local/bin/mootx01", "http://127.0.0.1:4242"),
    )
    .unwrap();

    assert_eq!(remove_one(&claude, &home, None).unwrap(), true);
    let bytes = std::fs::read(&config).unwrap();
    let root: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert!(root.get("mcpServers").and_then(|s| s.get(SERVER_NAME)).is_none());
}
