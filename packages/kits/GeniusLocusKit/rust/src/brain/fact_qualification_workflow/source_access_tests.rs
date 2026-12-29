// codechi:test rit
// brain/fact_qualification_workflow/source_access_tests.rs — unit tests of the
// source access posture read from a drawer.

use locus_kit::drawer::Drawer;

/// A drawer with the given raw fields.
fn drawer(sensitivity: i64, exportability: i64, provenance_sensitivity: i64, operational: i64) -> Drawer {
    let mut drawer = Drawer::new("d", "x", "room", "test", 0, "e");
    drawer.adjective_bitmap = (sensitivity << 6) | (exportability << 12);
    drawer.provenance = provenance_sensitivity << 30;
    drawer.operational_bitmap = operational;
    drawer
}
use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;

/// The gate's input is read from every sensitivity field the drawer
/// carries.
#[test]
fn the_gate_input_is_read_from_every_sensitivity_field_the_drawer_carries() {
    for (adjective, provenance) in [(0, 0), (16, 0), (0, 16), (16, 16)] {
        let access = super::source_access(&drawer(adjective, 32, provenance, 0));
        assert_eq!(access, fact_extraction_kit::FactSourceAccess { sensitivity: adjective, exportability: 32,
            provenance_sensitivity: provenance, vault_class: false });
        assert!(access.permits_leaving_device(), "{adjective} / {provenance}");
    }
    for (sensitivity, exportability, provenance, operational) in [
        (0, 0, 0, 0), (32, 32, 0, 0), (48, 32, 0, 0), (8, 32, 0, 0),
        (0, 32, 48, 0), (0, 32, 32, 0), (0, 32, 8, 0), (0, 32, 0, Flags::IS_VAULT_CLASS),
    ] {
        assert!(!super::source_access(&drawer(sensitivity, exportability, provenance, operational)).permits_leaving_device(),
            "{sensitivity} {exportability} {provenance} {operational:#x}");
    }
    // The vault-class leg reads bit 30; bit 18 (the reserved locked zone)
    // carries no sensitivity meaning.
    assert!(super::source_access(&drawer(0, 32, 0, Flags::IS_VAULT_CLASS)).vault_class);
    let locked = super::source_access(&drawer(0, 32, 0, Flags::IS_LOCKED_ZONE));
    assert!(!locked.vault_class && locked.permits_leaving_device());
    // The vault-import rule (ruling R1 A): an unmarked drawer captured on
    // channel ImportedFile by any actor but the JSON or palace importer is
    // vault-class; the two importers' drawers are not.
    let imported = locus_kit::drawer_operational::CaptureChannel::ImportedFile.raw_value();
    let unmarked = super::source_access(&drawer(0, 32, 0, imported));
    assert!(unmarked.vault_class && !unmarked.permits_leaving_device(), "an unmarked vault drawer is refused");
    for actor in locus_kit::vault_import_rule::OTHER_IMPORTERS {
        let mut json = drawer(0, 32, 0, imported);
        json.added_by = actor.to_string();
        let access = super::source_access(&json);
        assert!(!access.vault_class && access.permits_leaving_device(), "{actor}");
    }
}
