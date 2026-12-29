use crate::schema_kit_rename_absent_ledger_support::AbsentLedgerStore;
use persistence_kit::SchemaKitRenameOutcome;

#[test]
fn rename_on_absent_ledger_returns_no_row() {
    let cases: [(&str, fn() -> Option<AbsentLedgerStore>, &[&str]); 2] = [
        ("sqlite", AbsentLedgerStore::sqlite, &["table:items"]),
        ("postgresql", AbsentLedgerStore::postgres, &["moot.items"]),
    ];
    for (case, make, tables) in cases {
        let Some(mut store) = make() else { continue };
        assert_eq!(
            store.storage().rename_schema_kit("OldKit", "NewKit"),
            Ok(SchemaKitRenameOutcome::NoRow),
            "{case}"
        );
        assert_eq!(store.tables(), tables, "{case}: the rename creates no ledger and changes no table");
        assert_eq!(store.item_ids(), ["1"], "{case}: the user table keeps its row");
        store.storage().close().expect("close");
    }
}
