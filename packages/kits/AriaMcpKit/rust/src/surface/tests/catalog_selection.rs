// codechi:test rit
//! Unit tests that the selected catalog, its admission and its help agree; the fixture
//! readers they use are in `support.rs`.

use crate::surface::*;
use super::support::{fixture_variant_names, names};

/// The selected catalog, its admission and its help agree, and each pins
/// the exact ordered operation names: 86 with the vault off, 93 with it on
/// (the seven vault-gated operations are `moot_json_import`,
/// `moot_palace_import` and the five `moot_vault_*`). `selected` ignores
/// its memory flag, so both match the fixture's memory-off variants.
#[test]
fn selected_catalog_and_admission_match_each_other() {
    let vault_off_names = fixture_variant_names("vault_off_memory_off");
    let vault_on_names = fixture_variant_names("vault_on_memory_off");
    assert_eq!(vault_off_names.len(), 86);
    assert_eq!(vault_on_names.len(), 93);

    let surface = SelectedSurface::selected(false, true);
    let catalog = surface.catalog().as_array().unwrap();
    assert_eq!(catalog.len(), 86);
    assert_eq!(names(catalog), vault_off_names, "vault-off catalog names, in order");
    assert!(surface.accepted_arg_keys("moot_vault_export").is_none());
    assert!(surface.decode("moot_vault_export", &BTreeMap::new()).is_err());
    assert_eq!(surface.accepted_arg_keys("moot_monitoring_status"), Some(HashSet::new()));
    assert!(surface.decode("moot_monitoring_status", &BTreeMap::new()).unwrap().is_some());
    assert!(surface.decode("moot_file_memory", &BTreeMap::new()).is_err());

    let enabled = SelectedSurface::selected(true, false);
    let enabled_catalog = enabled.catalog().as_array().unwrap();
    assert_eq!(enabled_catalog.len(), 93);
    assert_eq!(names(enabled_catalog), vault_on_names, "vault-on catalog names, in order");
    assert!(enabled.accepted_arg_keys("moot_vault_export").is_some());
    assert_ne!(surface.capability_digest(), enabled.capability_digest());

    let help = crate::v2::help::resolve_help(
        surface.registry(),
        &crate::v2::help::V2HelpRequest::default(),
    )
    .unwrap()
    .as_value();
    let operations = help["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 86);
    let mut help_names = names(operations);
    help_names.sort();
    let mut sorted_vault_off = vault_off_names.clone();
    sorted_vault_off.sort();
    assert_eq!(help_names, sorted_vault_off, "help lists the vault-off catalog");
}
