// codechi:test zit

use locus_kit_schema_migrations::repair_locus_kit_access_fields;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use super::support::{NOW_MS, adjective_at, repair_estate, file_drawer, write_adjective, snapshot};

#[test]
fn declared_access_on_an_undeclared_state_is_not_rewritten() {
    let f = repair_estate();
    for raw in [7i64, 20, 35] {
        let drawer = file_drawer(&f, &format!("Undeclared state {raw}."));
        write_adjective(f.storage.as_ref(), "drawers", &drawer.id, adjective_at(raw, 6));
    }
    let before = snapshot(f.storage.as_ref(), "drawers");

    let counts = repair_locus_kit_access_fields(f.storage.as_ref(), Some(&mint_schema_upgrade_admission()), NOW_MS).expect("run");
    assert_eq!(counts.total(), 0, "and no such row is written");
    assert_eq!(snapshot(f.storage.as_ref(), "drawers"), before, "every drawer is as it was");
}
