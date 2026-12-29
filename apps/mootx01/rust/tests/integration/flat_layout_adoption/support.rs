use std::fs;

use genius_locus_kit::EstateCatalog;
use mootx01_cli::test_support::commands::{flat_layout_step_report, pre_catalog_estate_steps_report, FlatLayoutStepOutcome};
use mootx01_cli::test_support::{ConfigurationOverrideReset, ScratchDir};

pub(super) type Files = &'static [(&'static str, Option<&'static [u8]>)];

pub(super) const FLAT_KEY: &[u8] = &[0x41; 32];
pub(super) const OTHER_KEY: &[u8] = &[0x42; 32];
const NOW_MS: i64 = 1_700_000_000_000;

fn write_files(root: &ScratchDir, before: Files) {
    for (name, bytes) in before {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes.unwrap()).unwrap();
    }
}

pub(super) fn step_in(root: &ScratchDir, before: Files) -> (String, FlatLayoutStepOutcome) {
    write_files(root, before);
    EstateCatalog::set_configuration_directory_override(Some(root.path().to_path_buf()));
    let _reset = ConfigurationOverrideReset;
    flat_layout_step_report(NOW_MS)
}

pub(super) fn pre_catalog_steps_in(root: &ScratchDir, before: Files) -> Option<Result<(), String>> {
    write_files(root, before);
    EstateCatalog::set_configuration_directory_override(Some(root.path().to_path_buf()));
    let _reset = ConfigurationOverrideReset;
    pre_catalog_estate_steps_report(NOW_MS)
}

pub(super) fn assert_files(root: &ScratchDir, expected: Files, row: &str) {
    for (name, bytes) in expected {
        assert_eq!(fs::read(root.join(name)).ok().as_deref(), *bytes, "{row}: {name}");
    }
}

pub(super) fn expected_line(root: &ScratchDir, template: &str) -> String {
    let catalog = root.join("databases").join("default").join("estate.sqlite");
    template
        .replace("<root>", &root.path().display().to_string())
        .replace("<flat>", &root.join("estate.sqlite").display().to_string())
        .replace("<flat key>", &root.join("db.key").display().to_string())
        .replace("<catalog>", &catalog.display().to_string())
}
