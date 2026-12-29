// codechi:test rit
use super::super::*;
use crate::test_support::ScratchDir;
use genius_locus_kit::EstateCatalog;

/// An install that selects no client (nothing-selected path) must still
/// seed config.json with the default stats-store path. The seeder runs AFTER
/// the DB abort gate AND BEFORE the nothing-selected return in `run`.
///
/// This test drives `run` itself under the process-global
/// CONFIGURATION_TEST_LOCK so both the EstateCatalog and
/// `configuration_directory` (via XDG_DATA_HOME) land in a scratch
/// directory, isolating the test from the developer's real config.json.
#[test]
fn nothing_selected_install_seeds_stats_store_key() {
    use crate::core::estate_adoption::CONFIGURATION_TEST_LOCK;
    use moot_product_identity::{settings, storage::UNIX_DATA_FOLDER};

    // Lock the process-global configuration directory seam shared by all
    // tests that redirect EstateCatalog and configuration_directory.
    let _guard = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());

    // scratch_base is the XDG_DATA_HOME root; config_dir is what
    // configuration_directory resolves to under that root. The guard owns
    // the root and is moved into `Restore`, so the tree is removed only
    // after XDG_DATA_HOME has been put back.
    let scratch = ScratchDir::new("mootx01-w5");
    let scratch_base = scratch.path().to_path_buf();
    let config_dir = scratch_base.join(UNIX_DATA_FOLDER);
    std::fs::create_dir_all(&config_dir).unwrap();

    // Redirect EstateCatalog (used by handle_existing_database) and
    // configuration_directory (used by the seeding call) to the same
    // scratch directory.
    EstateCatalog::set_configuration_directory_override(Some(config_dir.clone()));
    let old_xdg = std::env::var("XDG_DATA_HOME").ok();
    std::env::set_var("XDG_DATA_HOME", &scratch_base);

    struct Restore {
        old_xdg: Option<String>,
        _scratch: ScratchDir,
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            EstateCatalog::set_configuration_directory_override(None);
            match &self.old_xdg {
                Some(v) => std::env::set_var("XDG_DATA_HOME", v),
                None => std::env::remove_var("XDG_DATA_HOME"),
            }
        }
    }
    let _restore = Restore { old_xdg, _scratch: scratch };

    // Precondition: config.json does not exist yet.
    let config_file = config_dir.join("config.json");
    assert!(!config_file.exists(), "scratch dir must start clean");

    // Drive run with an empty target list so selected is empty. All
    // interactive-write flags are disabled so only the seeder writes anything.
    let _ = run(
        Some(vec![]),   // target: empty selection → nothing-selected path
        Location::Global,
        true,           // yes
        false,          // grant_permissions
        true,           // no_permissions
        true,           // no_mgr
        true,           // no_daemon
        false,          // vault_on
        None,           // depth_arg
        None,           // db_arg
        true,           // no_encrypt
    );

    // The nothing-selected path returns without error. The exit code is not
    // asserted; the path is checked through its side effect, config.json being
    // seeded.
    assert!(
        config_file.exists(),
        "run() must seed config.json before the nothing-selected return (W-5); the seed is the only side effect this test checks"
    );

    // The seeded value must be present and under scratch.
    let loaded = settings::load(&config_dir);
    assert!(
        loaded.daemon_stats_store.is_some(),
        "seed must write daemon.stats_store to config.json (W-5)"
    );
    let store_path = loaded.daemon_stats_store.unwrap();
    assert!(
        store_path.starts_with(config_dir.to_string_lossy().as_ref()),
        "seeded path must be under the scratch config directory, not the real one; got: {store_path}"
    );

    // Idempotent: a second run call must leave the existing value untouched.
    let _ = run(Some(vec![]), Location::Global, true, false, true, true, true, false, None, None, true);
    let loaded2 = settings::load(&config_dir);
    assert_eq!(
        loaded2.daemon_stats_store.as_deref(),
        Some(store_path.as_str()),
        "seeder must not overwrite an existing value on repeated calls"
    );
}

/// Ordering: config.json must NOT be seeded when handle_existing_database
/// aborts before seeding. If the seeding call were moved above the DB
/// abort gate, this test would catch the violation (config.json would exist
/// despite the abort).
#[test]
fn seed_not_written_when_db_gate_aborts() {
    use crate::core::estate_adoption::CONFIGURATION_TEST_LOCK;
    use moot_product_identity::storage::UNIX_DATA_FOLDER;

    let _guard = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());

    let scratch = ScratchDir::new("mootx01-w5-ord");
    let scratch_base = scratch.path().to_path_buf();
    let config_dir = scratch_base.join(UNIX_DATA_FOLDER);
    std::fs::create_dir_all(&config_dir).unwrap();

    EstateCatalog::set_configuration_directory_override(Some(config_dir.clone()));
    let old_xdg = std::env::var("XDG_DATA_HOME").ok();
    std::env::set_var("XDG_DATA_HOME", &scratch_base);

    struct Restore {
        old_xdg: Option<String>,
        _scratch: ScratchDir,
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            EstateCatalog::set_configuration_directory_override(None);
            match &self.old_xdg {
                Some(v) => std::env::set_var("XDG_DATA_HOME", v),
                None => std::env::remove_var("XDG_DATA_HOME"),
            }
        }
    }
    let _restore = Restore { old_xdg, _scratch: scratch };

    // Write a malformed catalog so EstateCatalog::open fails inside
    // handle_existing_database, causing it to return Err before seeding.
    std::fs::write(config_dir.join("estatecatalog.json"), b"NOT_VALID_JSON").unwrap();

    let config_file = config_dir.join("config.json");
    assert!(!config_file.exists(), "no config.json before run()");

    // run should abort (handle_existing_database fails on the bad catalog).
    let _ = run(
        Some(vec![]),
        Location::Global,
        true,
        false,
        true,
        true,
        true,
        false,
        None,
        None,
        true,
    );

    // Ordering assertion: seeding must NOT have happened because the DB gate
    // aborted before the seeder call site. If the seeding call were
    // moved above handle_existing_database, config.json would exist here and
    // this assertion would fail.
    assert!(
        !config_file.exists(),
        "config.json must NOT be seeded when handle_existing_database aborts (W-5 ordering)"
    );
}
