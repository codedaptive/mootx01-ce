//! `Scratch`: a layout directory with a vault folder and a coordinator over a
//! `FakeVaultSync`, shared by the Obsidian integration tests.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use serde_json::Value;
use tempfile::TempDir;
use uuid::Uuid;

use super::fake_vault_sync::FakeVaultSync;
use super::obsidian_fake_constants::ESTATE;
use crate::community::obsidian::CommunityObsidianCoordinator;

pub struct Scratch {
    pub root: TempDir,
    pub vault: PathBuf,
    pub sync: Arc<FakeVaultSync>,
}

impl Scratch {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let vault = root.path().join("vault");
        fs::create_dir(&vault).unwrap();
        Self { root, vault, sync: Arc::new(FakeVaultSync::default()) }
    }

    /// A coordinator for `ESTATE` whose clock reads 2025-11-16T13:33:20.000Z.
    pub fn coordinator(&self) -> CommunityObsidianCoordinator {
        self.coordinator_for(ESTATE)
    }

    /// A coordinator for `estate` over this layout directory, with the same
    /// clock as `coordinator`.
    pub fn coordinator_for(&self, estate: &str) -> CommunityObsidianCoordinator {
        CommunityObsidianCoordinator::new(
            self.root.path().to_path_buf(), Uuid::parse_str(estate).unwrap(), self.sync.clone(),
            Arc::new(|| 1_763_300_000_000), None,
        )
    }

    pub fn url(&self) -> String { format!("file://{}", self.vault.display()) }

    pub fn write(&self, name: &str, value: Value) {
        fs::write(self.root.path().join(name), serde_json::to_vec(&value).unwrap()).unwrap();
    }

    pub fn read(&self, name: &str) -> Value {
        serde_json::from_slice(&fs::read(self.root.path().join(name)).unwrap()).unwrap()
    }
}
