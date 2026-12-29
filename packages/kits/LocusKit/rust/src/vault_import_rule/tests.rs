// codechi:test zit
use super::*;
use crate::drawer::Drawer;
use crate::drawer_operational::{CaptureChannel, DrawerFeatureFlags};

/// The rule: channel `ImportedFile` and an actor not in the deny-list.
#[test]
fn the_rule_is_channel_imported_file_and_an_actor_not_in_the_deny_list() {
    let imported = CaptureChannel::ImportedFile.raw_value();
    let typed = CaptureChannel::Typed.raw_value();
    assert!(matches(imported, Some("vaultkit-import")));
    assert!(matches(imported | (1 << 15), Some("claude")), "any other actor, other bits ignored");
    assert!(matches(imported, None), "an unknown actor matches");
    assert!(!matches(imported, Some(JSON_IMPORTER_ACTOR)));
    assert!(!matches(imported, Some(PALACE_IMPORTER_ACTOR)));
    assert!(!matches(typed, Some("vaultkit-import")));
    assert!(!matches(imported | 0x20, Some("vaultkit-import")), "another raw channel value");
    // Vault-sourced: the mark or the rule.
    assert!(is_vault_sourced(typed | DrawerFeatureFlags::IS_VAULT_CLASS, Some(JSON_IMPORTER_ACTOR)));
    assert!(is_vault_sourced(imported, Some("vaultkit-import")));
    assert!(!is_vault_sourced(imported, Some(JSON_IMPORTER_ACTOR)));
    let mut drawer = Drawer::new("d", "c", "p", "vault-author", 0, "e");
    drawer.operational_bitmap = imported;
    assert!(drawer.matches_vault_import_rule() && drawer.is_vault_sourced());
    assert_eq!(OTHER_IMPORTERS, ["jsonimportbridge-import", "palacebridge-import"]);
}
