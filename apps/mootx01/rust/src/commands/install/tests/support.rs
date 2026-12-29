use std::path::Path;

use crate::core::clients::{self, McpClient, SERVER_NAME};
use crate::core::depth;
use crate::test_support::ScratchDir;
use genius_locus_kit::{EstateCatalog, EstateRecord};
use genius_locus_kit_migrations as manifest_refresh;

pub(super) fn plugin_test_home(tag: &str) -> ScratchDir {
    let home = ScratchDir::new(&format!("mootx01-plugin-dedupe-{tag}"));
    std::fs::create_dir_all(&home).unwrap();
    home
}

pub(super) fn write_installed_plugins(home: &Path, plugin_id: &str) {
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = serde_json::json!({
        "version": 2,
        "plugins": { plugin_id: [{"scope": "user", "installPath": "x", "version": "1.0.15"}] },
    });
    std::fs::write(dir.join("installed_plugins.json"), body.to_string()).unwrap();
}

pub(super) fn write_settings(home: &Path, json_text: &str) {
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::write(home.join(".claude").join("settings.json"), json_text).unwrap();
}

pub(super) fn claude_code_client() -> McpClient {
    clients::supported().into_iter().find(|c| c.id == "claude-code").unwrap()
}

pub(super) fn read_direct_entry(client: &McpClient, home: &Path) -> Option<serde_json::Value> {
    let config = client.config_path(home)?;
    let bytes = std::fs::read(&config).ok()?;
    let root: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    root.get(client.json_servers_key())?.get(SERVER_NAME).cloned()
}

/// A `depth::ClaudeCliRunning` fake that records every CLI invocation and reports success.
pub(super) struct FakeClaudeCliRunner {
    pub(super) invoked: std::cell::RefCell<Vec<Vec<String>>>,
}
impl FakeClaudeCliRunner {
    pub(super) fn new() -> Self {
        FakeClaudeCliRunner { invoked: std::cell::RefCell::new(Vec::new()) }
    }
}
impl depth::ClaudeCliRunning for FakeClaudeCliRunner {
    fn run(&self, args: &[&str]) -> bool {
        self.invoked.borrow_mut().push(args.iter().map(|s| s.to_string()).collect());
        true
    }
}

pub(super) fn never() -> bool {
    panic!("prompt must not be reached in this branch")
}

pub(super) fn stale_plaintext_estate(scratch: &ScratchDir, name: &str) -> EstateRecord {
    use genius_locus_kit::{EstateBackend, EstateManifestEncryption, EstateRecordKind};
    let record = EstateRecord::with(
        name,
        scratch.join(name),
        EstateRecordKind::Registered,
        EstateBackend::Sqlite,
    );
    std::fs::create_dir_all(&record.directory).unwrap();
    std::fs::write(record.database_path(), b"").unwrap();
    let manifest = genius_locus_kit::EstateManifest::new(name, manifest_refresh::composite_schema_version(),
        genius_locus_kit::estate_format::EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext, "2023-11-14T22:13:20Z");
    EstateCatalog::write_manifest(&manifest, &record).unwrap();
    assert!(
        matches!(manifest_refresh::declares_plaintext(&record), Ok(true)),
        "the stale plaintext declaration is in place before the replace"
    );
    record
}

pub(super) fn absent_stale_plaintext_estate(scratch: &ScratchDir, name: &str) -> EstateRecord {
    let record = stale_plaintext_estate(scratch, name);
    std::fs::remove_file(record.database_path()).unwrap();
    record
}

pub(super) fn register_for_clear(scratch: &ScratchDir, record: &EstateRecord) -> (
    crate::test_support::ConfigurationOverrideReset, std::sync::MutexGuard<'static, ()>,
) {
    let guard = crate::test_support::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let reset = crate::test_support::ConfigurationOverrideReset;
    EstateCatalog::open().unwrap().register(&record.name, &record.directory, record.backend.clone()).unwrap();
    (reset, guard)
}

pub(super) fn clear_declaration(record: &EstateRecord) -> Result<bool, super::super::StalePlaintextDeclarationError> {
    use genius_locus_kit::EstateDeclarationClearError;
    use super::super::StalePlaintextDeclarationError;
    genius_locus_kit::EstateOpenPosture::clear_plaintext_declaration(&EstateCatalog::load().unwrap(), record)
        .map_err(|error| match error {
            EstateDeclarationClearError::Contradicted(mismatch) => StalePlaintextDeclarationError::PostureRefused(mismatch),
            EstateDeclarationClearError::Catalog(cause) => StalePlaintextDeclarationError::ManifestWriteFailedWithoutKey(cause.to_string()),
        })
}

pub(super) fn encrypted_manifest_of(record: &EstateRecord) -> genius_locus_kit::EstateManifest {
    let mut manifest = genius_locus_kit::EstateCatalog::read_manifest(record).unwrap();
    manifest.encryption = genius_locus_kit::EstateManifestEncryption::Encrypted;
    manifest
}
