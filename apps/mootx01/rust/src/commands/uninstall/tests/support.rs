use std::path::{Path, PathBuf};

use serde_json::json;

use crate::commands::harness_memory::{merge_settings, write_settings};
use crate::test_support::ScratchDir;

pub(super) fn hook_path(home: &Path) -> PathBuf {
    #[cfg(target_os = "windows")]
    { home.join(".mootx01/hooks/capture-harness-memory.bat") }
    #[cfg(not(target_os = "windows"))]
    { home.join(".mootx01/hooks/capture-harness-memory.sh") }
}

pub(super) fn settings_path(home: &Path) -> PathBuf {
    home.join(".claude/settings.json")
}

pub(super) fn claude_md_path(home: &Path) -> PathBuf {
    home.join(".claude/CLAUDE.md")
}

pub(super) fn enabled_settings(home: &Path) {
    let settings = merge_settings(json!({}), &hook_path(home).to_string_lossy());
    write_settings(&settings_path(home), &settings).unwrap();
}

fn hook_file(home: &Path) {
    std::fs::create_dir_all(hook_path(home).parent().unwrap()).unwrap();
    std::fs::write(hook_path(home), b"#!/bin/sh\n").unwrap();
}

pub(super) fn enabled(home: &Path) {
    enabled_settings(home);
    hook_file(home);
}

pub(super) fn enabled_with_hook_directory(home: &Path) {
    enabled_settings(home);
    std::fs::create_dir_all(hook_path(home)).unwrap();
    std::fs::write(hook_path(home).join("inside"), b"kept").unwrap();
}

pub(super) fn unparsable_settings(home: &Path) {
    std::fs::create_dir_all(settings_path(home).parent().unwrap()).unwrap();
    std::fs::write(settings_path(home), b"{\"hooks\":").unwrap();
}

pub(super) fn enabled_with_claude_md_directory(home: &Path) {
    enabled(home);
    std::fs::create_dir_all(claude_md_path(home)).unwrap();
}

pub(super) fn hook_with_claude_md_directory(home: &Path) {
    hook_file(home);
    std::fs::create_dir_all(claude_md_path(home)).unwrap();
}

pub(super) fn clean(_: &Path) {}

pub(super) enum Output {
    Exact(&'static str),
    At(fn(&Path) -> PathBuf, &'static str),
    AtEnding(fn(&Path) -> PathBuf, &'static str),
}

pub(super) type Row = (&'static str, fn(&Path), bool, bool, u32, bool, Output);

pub(super) fn never_called() -> bool {
    panic!("prompt must not be reached in this branch")
}

pub(super) fn tmp_home(tag: &str) -> ScratchDir {
    let d = ScratchDir::new(&format!("mootx01-retention-{tag}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub(super) struct Configured {
    pub(super) configuration: std::path::PathBuf,
    pub(super) home: std::path::PathBuf,
    pub(super) root: std::path::PathBuf,
    _reset: crate::test_support::ConfigurationOverrideReset,
    _scratch: ScratchDir,
    _lock: std::sync::MutexGuard<'static, ()>,
}

pub(super) fn configured(tag: &str) -> Configured {
    let lock = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let scratch = tmp_home(tag);
    let root = std::fs::canonicalize(&scratch).unwrap();
    let configuration = root.join("config");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(configuration.clone()));
    Configured {
        configuration,
        home: root.join("home"),
        root,
        _reset: crate::test_support::ConfigurationOverrideReset,
        _scratch: scratch,
        _lock: lock,
    }
}
