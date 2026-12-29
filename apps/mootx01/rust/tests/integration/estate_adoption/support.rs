use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use genius_locus_kit::EstateCatalog;
use mootx01_cli::test_support::{set_legacy_base_override, ScratchDir};

// These overrides are process-global; all tests in this binary share this lock.
static CONFIGURATION_TEST_LOCK: Mutex<()> = Mutex::new(());

pub(super) struct Scratch {
    pub(super) legacy: PathBuf,
    pub(super) configuration: PathBuf,
    _scratch: ScratchDir,
    _guard: MutexGuard<'static, ()>,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        set_legacy_base_override(None);
        EstateCatalog::set_configuration_directory_override(None);
    }
}

pub(super) fn scratch(tag: &str) -> Scratch {
    let guard = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let dir = ScratchDir::new(&format!("mootx01-open-{tag}"));
    fs::create_dir_all(&dir).unwrap();
    let root = fs::canonicalize(&dir).unwrap();
    let legacy = root.join("MOOTx01");
    let configuration = root.join(moot_product_identity::storage::APPLICATION_SUPPORT_FOLDER);
    write_file(&legacy.join("databases/default/estate.sqlite"), "estate-bytes");
    write_file(&legacy.join("lattice/WordClassTable.json"), "{\"merged\":true}");
    set_legacy_base_override(Some(legacy.clone()));
    EstateCatalog::set_configuration_directory_override(Some(configuration.clone()));
    Scratch { legacy, configuration, _scratch: dir, _guard: guard }
}

pub(super) fn write_file(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}
