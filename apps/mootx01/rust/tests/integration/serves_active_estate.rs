//! `serves_active_estate`: a serve is a serve of the active estate when the record
//! `--db` selected is the install catalog's active record. The active name and the
//! path of the active estate's directory are; another registered estate and a
//! transient path are not.
//!
//! Integration group: it creates a real estate catalog in a scratch configuration
//! directory and selects through the real catalog open.

extern crate sqlcipher;

use genius_locus_kit::{EstateBackend, EstateCatalog};
use mootx01_cli::commands::serves_active_estate::serves_active_estate;
use mootx01_cli::core::estate_open::catalog;

#[test]
fn db_selecting_the_active_record_applies_recorded_mounts() {
    struct ConfigurationOverride;
    impl Drop for ConfigurationOverride {
        fn drop(&mut self) {
            EstateCatalog::set_configuration_directory_override(None);
        }
    }

    let scratch = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let _override = ConfigurationOverride;
    let mut initial = EstateCatalog::create().unwrap();
    initial
        .register("work", &scratch.path().join("databases/work"), EstateBackend::Sqlite)
        .unwrap();

    let active_directory = initial.active().directory.to_string_lossy().into_owned();
    let elsewhere_default = scratch.path().join("elsewhere/default").to_string_lossy().into_owned();
    let cases = [
        ("default", true),
        (active_directory.as_str(), true),
        ("work", false),
        (elsewhere_default.as_str(), false),
    ];
    for (value, expected) in cases {
        let install = catalog(None).unwrap();
        let selected = catalog(Some(value)).unwrap();
        assert_eq!(serves_active_estate(selected.active(), &install), expected, "selector: {value}");
    }
}
