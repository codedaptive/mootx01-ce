// codechi:test rit
use crate::core::clients::supported;
use crate::core::clients::test_support::tmp_home;

#[test]
fn claude_code_detected_via_dotclaude_json_or_dotclaude_dir() {
    let home = tmp_home("claude-code-detected");
    let client = supported().into_iter().find(|c| c.id == "claude-code").unwrap();
    assert!(!client.detected(&home));
    std::fs::write(home.join(".claude.json"), b"{}").unwrap();
    assert!(client.detected(&home), "the config file alone establishes detection");
    std::fs::remove_file(home.join(".claude.json")).unwrap();
    std::fs::create_dir(home.join(".claude")).unwrap();
    assert!(client.detected(&home), "the directory alone establishes detection");
}

#[test]
fn cline_detected_only_when_extension_dir_matches() {
    let home = tmp_home("cline-detected");
    let client = supported().into_iter().find(|c| c.id == "cline").unwrap();
    std::fs::create_dir_all(home.join(".vscode/extensions")).unwrap();
    assert!(!client.detected(&home));
    std::fs::create_dir(home.join(".vscode/extensions/saoudrizwan.claude-dev-3.0.0")).unwrap();
    assert!(client.detected(&home));
}

#[test]
fn cline_absent_when_extensions_dir_has_no_match() {
    let home = tmp_home("cline-unrelated-extensions");
    let client = supported().into_iter().find(|c| c.id == "cline").unwrap();
    for name in ["other.extension-1.0.0", "other.claude-dev-3.0.0"] {
        std::fs::create_dir_all(home.join(".vscode/extensions").join(name)).unwrap();
    }
    assert!(!client.detected(&home));
}

#[test]
fn continue_detected_via_dot_continue_dir() {
    let home = tmp_home("continue-detected");
    let client = supported().into_iter().find(|c| c.id == "continue").unwrap();
    assert!(!client.detected(&home));
    std::fs::create_dir(home.join(".continue")).unwrap();
    assert!(client.detected(&home));
}

#[test]
fn no_client_detected_in_an_empty_home() {
    let home = tmp_home("empty-home-detection");
    // App-bundle and Windows installation probes are host-global; only
    // home-local probes can assert absence independently of this machine.
    for client in supported().into_iter().filter(|client| {
        client.id != "claude-desktop" && !(cfg!(target_os = "macos")
            && ["cursor", "codex", "antigravity", "kiro"].contains(&client.id))
    }) {
        assert!(!client.detected(&home), "{} detected in an empty scratch home", client.id);
    }
    assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0, "detection writes nothing");
}

// On macOS, /Applications/Codex.app is a valid detection signal for the
// single "codex" entry. If the app is installed on the test machine the
// "absent home dot-file" assertions are always true (the app fires first),
// so we skip that part and only verify the positive case.
#[cfg(not(target_os = "macos"))]
#[test]
fn codex_detected_via_config_and_dir_non_macos() {
    // On non-macOS: the "codex" entry detects when ~/.codex/config.toml exists
    // OR the ~/.codex directory exists (covers CLI before config is written).
    let home = tmp_home("codex-detect");
    let cx = supported().into_iter().find(|c| c.id == "codex").unwrap();
    assert!(!cx.detected(&home), "absent .codex must not detect");
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    assert!(cx.detected(&home), "present .codex dir must detect");
    std::fs::write(home.join(".codex/config.toml"), "model = \"o3\"\n").unwrap();
    assert!(cx.detected(&home), "present .codex/config.toml must detect");
}

#[test]
fn codex_detected_when_config_toml_present() {
    // Cross-platform: the "codex" entry always detects when config.toml exists.
    let home = tmp_home("codex-detect-config");
    let cx = supported().into_iter().find(|c| c.id == "codex").unwrap();
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    std::fs::write(home.join(".codex/config.toml"), "model = \"o3\"\n").unwrap();
    assert!(cx.detected(&home), "present .codex/config.toml must detect");
}

#[test]
fn grok_detected_via_dotgrok_dir() {
    let home = tmp_home("grok-detect");
    let gk = supported().into_iter().find(|c| c.id == "grok").unwrap();
    assert!(!gk.detected(&home), "absent .grok must not detect");
    std::fs::create_dir_all(home.join(".grok")).unwrap();
    assert!(gk.detected(&home), "present .grok dir must detect");
}
