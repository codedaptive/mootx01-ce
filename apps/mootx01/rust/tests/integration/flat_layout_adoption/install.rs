// codechi:test zit
use std::fs;
use std::process::ExitCode;

use genius_locus_kit::EstateCatalog;
use mootx01_cli::cli::Location;
use mootx01_cli::commands::install::run;
use mootx01_cli::exit;
use mootx01_cli::test_support::commands::without_resident_daemon;
use mootx01_cli::test_support::{ConfigurationOverrideReset, ScratchDir, CONFIGURATION_TEST_LOCK};

#[test]
fn install_moves_a_flat_estate_before_it_opens_the_catalog() {
    let _lock = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let root = ScratchDir::new("install-flat-estate");
    fs::create_dir_all(root.path()).unwrap();
    fs::write(root.join("estate.sqlite"), b"flat").unwrap();
    EstateCatalog::set_configuration_directory_override(Some(root.path().to_path_buf()));
    let _reset = ConfigurationOverrideReset;

    let code = without_resident_daemon(|| {
        run(Some(vec!["no-such-client".into()]), Location::Global, true, false, true, true, true, false, None, None, false)
    });

    assert_eq!(code, Some(ExitCode::from(exit::FAILURE)), "the unknown client stops the install after the catalog open");
    assert!(!root.join("estate.sqlite").exists());
    assert_eq!(fs::read(root.join("databases/default/estate.sqlite")).unwrap(), b"flat");
}
