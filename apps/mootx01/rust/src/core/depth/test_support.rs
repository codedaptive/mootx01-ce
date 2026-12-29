//! Fixtures for the depth tests: fake `claude` and `codex` runners, scratch homes, a staged
//! bundle and the server maps of the embedded packages.

use std::path::{Path, PathBuf};

use crate::test_support::ScratchDir;

use super::{ClaudeCliRunning, CodexCliRunning, InstallBundle};

pub(super) struct FakeCodexCli {
    replies: std::cell::RefCell<std::collections::VecDeque<Option<String>>>,
    pub(super) calls: std::cell::RefCell<Vec<Vec<String>>>,
}
impl FakeCodexCli {
    pub(super) fn new(replies: Vec<Option<&str>>) -> Self {
        Self {
            replies: std::cell::RefCell::new(replies.into_iter().map(|s| s.map(str::to_string)).collect()),
            calls: std::cell::RefCell::new(Vec::new()),
        }
    }
}
impl CodexCliRunning for FakeCodexCli {
    fn run(&self, args: &[&str]) -> Option<String> {
        self.calls.borrow_mut().push(args.iter().map(|s| s.to_string()).collect());
        self.replies.borrow_mut().pop_front().expect("unexpected Codex CLI call")
    }
}
pub(super) fn codex_test_home() -> ScratchDir {
    let home = ScratchDir::new("moot-codex");
    std::fs::create_dir_all(&home).unwrap();
    home
}
pub(super) fn codex_current_registry() -> String {
    let bundle = InstallBundle::embedded();
    let manifest: serde_json::Value = serde_json::from_str(
        &bundle.package_files("codex")[".codex-plugin/plugin.json"]).unwrap();
    serde_json::json!({"installed":[{"pluginId":"mootx01@mootx01", "installed":true,
        "enabled":true,"version":manifest["version"]}]}).to_string()
}

pub(super) fn staged_bundle_json(version: &str) -> String {
    format!(r#"{{
          "schemaVersion": 1,
          "ariaVersion": "{version}",
          "ariaBundleIdentity": "mootx01/fixture/selected",
          "skillMarkdown": "shared teaching",
          "skillMarkdownByHost": {{"codex": "codex teaching"}},
          "installMap": {{"hosts": [{{
            "id": "codex", "displayName": "Codex", "family": "manifestBundle",
            "mcpMapKey": "mcpServers", "mcpUserFormat": "json",
            "mcpUserPath": "~/.codex/config.json", "roadmap": "now",
            "skillUserPath": "~/.codex/skills/mootx01-memory/SKILL.md"
          }}]}},
          "packages": {{}}
        }}"#)
}

pub(super) fn tmp_home(tag: &str) -> ScratchDir {
    let d = ScratchDir::new(&format!("mootx01-depth-{tag}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Join a `/`-separated relative path onto `home` segment-by-segment, the
/// same way the production path builders (`expand_tilde`) do. This yields
/// native separators on every platform — `PathBuf::join` on a single
/// `/`-containing string keeps the `/` literally on Windows, which would not
/// match the backslash paths the code produces there.
pub(super) fn join_rel(home: &Path, rel: &str) -> PathBuf {
    let mut p = home.to_path_buf();
    for seg in rel.split('/') {
        if !seg.is_empty() {
            p = p.join(seg);
        }
    }
    p
}

/// Test double for `ClaudeCliRunning`. `RefCell` is fine — every test
/// using this drives it synchronously, single-threaded.
pub(super) struct FakeClaudeCliRunner {
    should_succeed: bool,
    invoked: std::cell::RefCell<Vec<Vec<String>>>,
}

impl FakeClaudeCliRunner {
    pub(super) fn new(should_succeed: bool) -> Self {
        FakeClaudeCliRunner { should_succeed, invoked: std::cell::RefCell::new(Vec::new()) }
    }
    pub(super) fn invocations(&self) -> Vec<Vec<String>> {
        self.invoked.borrow().clone()
    }
}

impl ClaudeCliRunning for FakeClaudeCliRunner {
    fn run(&self, args: &[&str]) -> bool {
        self.invoked.borrow_mut().push(args.iter().map(|s| s.to_string()).collect());
        self.should_succeed
    }
}

pub(super) fn write_installed_plugins(home: &Path, version: &str) {
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = format!(
        r#"{{"version":2,"plugins":{{"mootx01@mootx01":[{{"scope":"user","installPath":"cache/mootx01/mootx01/{version}","version":"{version}"}}]}}}}"#
    );
    std::fs::write(dir.join("installed_plugins.json"), body).unwrap();
}

/// The map key a package's MCP manifest files the server entry under.
/// Most hosts use `mcpServers`; VS Code / GitHub Copilot uses `servers`.
const SERVER_MAP_KEYS: [&str; 2] = ["mcpServers", "servers"];

/// A generated plugin entry carries its endpoint under one of these. Most
/// hosts use `url`; Antigravity's schema names it `serverUrl`.
pub(super) const URL_KEYS: [&str; 2] = ["url", "serverUrl"];

/// Every JSON file in `host_id`'s package that declares a server map, as
/// (relative path, map key, the server map).
pub(super) fn server_maps(host_id: &str) -> Vec<(String, &'static str, serde_json::Map<String, serde_json::Value>)> {
    let mut found = Vec::new();
    for (rel, contents) in InstallBundle::embedded().package_files(host_id) {
        if !rel.ends_with(".json") {
            continue;
        }
        let Ok(root) = serde_json::from_str::<serde_json::Value>(&contents) else {
            continue;
        };
        for key in SERVER_MAP_KEYS {
            if let Some(servers) = root.get(key).and_then(|v| v.as_object()) {
                found.push((rel.clone(), key, servers.clone()));
            }
        }
    }
    found
}
