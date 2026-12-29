// codechi:test rit
use super::*;
use crate::core::clients;
use crate::core::depth::{plugin_install_directory, ProcessClaudeCliRunner};
use crate::core::depth::test_support::{join_rel, tmp_home, write_installed_plugins, FakeClaudeCliRunner};

#[test]
fn server_depth_is_noop() {
    let home = tmp_home("server");
    assert_eq!(apply("claude-code", InstallDepth::Server, &home, false, &ProcessClaudeCliRunner).unwrap(), DepthOutcome::Server);
}

#[test]
fn skills_depth_writes_canonical_skill() {
    let home = tmp_home("skills");
    let outcome = apply("claude-code", InstallDepth::Skills, &home, false, &ProcessClaudeCliRunner).unwrap();
    let dest = join_rel(&home, ".claude/skills/mootx01-memory/SKILL.md");
    assert_eq!(outcome, DepthOutcome::Skills(dest.display().to_string()));
    let written = std::fs::read_to_string(&dest).unwrap();
    assert_eq!(written, InstallBundle::embedded().skill_markdown_for_host("claude-code"));
}

#[test]
fn plugin_depth_installs_package() {
    let home = tmp_home("plugin");
    let outcome = apply("claude-code", InstallDepth::Plugin, &home, false, &ProcessClaudeCliRunner).unwrap();
    let root = join_rel(&home, ".claude/mootx01-plugin");
    assert_eq!(outcome, DepthOutcome::Plugin(root.display().to_string()));
    assert!(root.join("skills/mootx01-memory/SKILL.md").exists());
    assert!(root.join(".claude-plugin/plugin.json").exists());
}

#[test]
fn plugin_falls_back_to_skills_for_module_host() {
    let home = tmp_home("fallback");
    let outcome = apply("opencode", InstallDepth::Plugin, &home, false, &ProcessClaudeCliRunner).unwrap();
    let dest = join_rel(&home, ".config/opencode/skills/mootx01-memory/SKILL.md");
    match outcome {
        DepthOutcome::PluginFellBackToSkills(path, reason) => {
            assert_eq!(path, dest.display().to_string());
            assert!(!reason.is_empty());
        }
        other => panic!("expected fallback, got {other:?}"),
    }
    assert!(dest.exists());
}

#[test]
fn mcp_only_client_degrades_to_server() {
    let home = tmp_home("mcp-only");
    assert_eq!(apply("claude-desktop", InstallDepth::Plugin, &home, false, &ProcessClaudeCliRunner).unwrap(), DepthOutcome::Server);
    assert_eq!(apply("kiro", InstallDepth::Skills, &home, false, &ProcessClaudeCliRunner).unwrap(), DepthOutcome::Server);
}

/// an HTTP-shaped plugin entry (claude-code's
/// `.mcp.json`, plugin-owned MCP connections) must NOT get an env block even under
/// vault-off — client-side env on an HTTP entry is inert (the resident
/// daemon is the actual server, and it carries the vault posture in its
/// own service-manager environment, wired independently at
/// daemon-registration time).
#[test]
fn vault_off_skips_http_shaped_entry() {
    let home = tmp_home("vault-off");
    let outcome = apply("claude-code", InstallDepth::Plugin, &home, true, &ProcessClaudeCliRunner).unwrap();
    let root = join_rel(&home, ".claude/mootx01-plugin");
    assert_eq!(outcome, DepthOutcome::Plugin(root.display().to_string()));

    let mcp_path = root.join(".mcp.json");
    let mcp_text = std::fs::read_to_string(&mcp_path).unwrap();
    let mcp: serde_json::Value =
        serde_json::from_str(&mcp_text).expect(".mcp.json must be valid JSON");
    let server = &mcp["mcpServers"][clients::PLUGIN_SERVER_NAME];
    assert!(server.get("command").is_none(), "claude-code's plugin entry must remain HTTP-shaped");
    assert_eq!(server["env"], serde_json::Value::Null, "HTTP-shaped entries must never get a client-side env block");
    assert_eq!(server["type"], "http");
    assert!(server.get("url").is_some());

    // Plugin-metadata JSON (no mcpServers) must not gain a spurious env key.
    let meta_path = root.join(".claude-plugin/plugin.json");
    let meta_text = std::fs::read_to_string(&meta_path).unwrap();
    let meta: serde_json::Value = serde_json::from_str(&meta_text).unwrap();
    assert!(meta.get("env").is_none(), "plugin metadata must not be patched");

    // SKILL.md must be present and unmodified.
    assert!(root.join("skills/mootx01-memory/SKILL.md").exists());
}

/// vault-on (default) must NOT inject an env block — absent MOOTX01_VAULT
/// means vault-on.
#[test]
fn vault_on_does_not_inject_env() {
    let home = tmp_home("vault-on");
    apply("claude-code", InstallDepth::Plugin, &home, false, &ProcessClaudeCliRunner).unwrap();
    let root = join_rel(&home, ".claude/mootx01-plugin");
    let mcp_text = std::fs::read_to_string(root.join(".mcp.json")).unwrap();
    let mcp: serde_json::Value = serde_json::from_str(&mcp_text).unwrap();
    assert_eq!(
        mcp["mcpServers"][clients::PLUGIN_SERVER_NAME]["env"],
        serde_json::Value::Null,
        "vault-on must leave env absent (absent = vault-on)"
    );
}

#[test]
fn stranded_cache_refresh_failure_does_not_fail_install() {
    let home = tmp_home("stranded-fail");
    write_installed_plugins(&home, "1.0.11");
    // should_succeed: false simulates both "claude CLI absent from PATH"
    // and "claude plugin update exited nonzero" — both fall back to a
    // printed instruction, never a propagated error.
    let fake = FakeClaudeCliRunner::new(false);
    let outcome = apply("claude-code", InstallDepth::Plugin, &home, false, &fake).unwrap();
    assert!(matches!(outcome, DepthOutcome::Plugin(_)), "install must succeed even when the cache-refresh CLI fails");
    assert_eq!(fake.invocations().len(), 1);
}

#[test]
fn stranded_cache_refresh_scoped_to_claude_code() {
    let home = tmp_home("stranded-scope");
    write_installed_plugins(&home, "1.0.11");
    let fake = FakeClaudeCliRunner::new(true);
    apply("cursor", InstallDepth::Plugin, &home, false, &fake).unwrap();
    assert!(fake.invocations().is_empty(), "the stranded-cache refresh is Claude-Code specific");
}

/// Regression: a stdio-era install converges to HTTP-only. Starting state:
/// a stale marketplace dir with a stdio .mcp.json, a cache pinned to the
/// stdio manifest, and a binary upgraded past it. After `mootx01 install`
/// or `upgrade` (plus the plugin update and a Claude restart) the package is
/// HTTP-shaped. Exercised via the injectable seam.
#[test]
fn stdio_era_install_converges_to_http() {
    let home = tmp_home("stdio-era");

    // Today's exact broken state: a stale hand-written plugin dir with a
    // bare stdio .mcp.json, AND a cache pinned to that stdio manifest.
    let plugin_dir = join_rel(&home, ".claude/mootx01-plugin");
    std::fs::create_dir_all(&plugin_dir).unwrap();
    std::fs::write(
        plugin_dir.join(".mcp.json"),
        r#"{"mcpServers":{"mootx01":{"command":"mootx01","args":["serve"]}}}"#,
    )
    .unwrap();
    write_installed_plugins(&home, "1.0.11");

    // The exact check `mootx01 upgrade` uses before rematerializing.
    let bundle = InstallBundle::embedded();
    let host = bundle.host("claude-code").unwrap();
    assert!(plugin_install_directory(host, &home).exists());

    let fake = FakeClaudeCliRunner::new(true);
    let outcome = apply("claude-code", InstallDepth::Plugin, &home, false, &fake).unwrap();
    assert!(matches!(outcome, DepthOutcome::Plugin(_)));

    let mcp_text = std::fs::read_to_string(plugin_dir.join(".mcp.json")).unwrap();
    let mcp_json: serde_json::Value = serde_json::from_str(&mcp_text).unwrap();
    assert_eq!(
        mcp_json["mcpServers"][clients::PLUGIN_SERVER_NAME]["type"], "http",
        "converged package must be HTTP-shaped"
    );
    assert!(!mcp_text.contains("\"serve\""), "stdio-era serve entry must not survive rematerialization");
    // The fixture's cache carries no .mcp.json, so after the version-only
    // update the refresh reads it as stale and rebuilds it by reinstalling.
    assert_eq!(
        fake.invocations().iter().map(|c| c[1].as_str()).collect::<Vec<_>>(),
        vec!["update", "uninstall", "install"],
        "the stranded cache must be refreshed as part of convergence"
    );
}
