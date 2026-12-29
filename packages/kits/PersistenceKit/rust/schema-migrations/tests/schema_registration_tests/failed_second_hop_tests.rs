// codechi:test zit

use super::open_support::{open_failing_nil_start, physical_records_columns, records_columns, registered};
use super::target_support::{failing_ladder, label_index, KIT};
use persistence_kit::Storage;

#[test]
fn nil_start_failed_second_hop_registers_the_target_version() {
    let Some(fx) = open_failing_nil_start("nil_start_failed_second_hop_registers_the_target_version") else { return };
    assert_eq!(
        registered(&fx.storage).version,
        3,
        "a nil-start open registers the target's version, not the first committed hop's"
    );
    assert_eq!(
        registered(&fx.storage).kit_id,
        KIT,
        "a nil-start open registers the target's kit id"
    );
}

#[test]
fn nil_start_failed_second_hop_registers_the_target_indices() {
    let Some(fx) = open_failing_nil_start("nil_start_failed_second_hop_registers_the_target_indices") else { return };
    assert_eq!(
        format!("{:?}", registered(&fx.storage).indices),
        format!("{:?}", vec![label_index()]),
        "a nil-start open registers the target's indices, not an empty list"
    );
    assert_eq!(
        registered(&fx.storage).kit_id,
        KIT,
        "a nil-start open registers the target's kit id"
    );
}

#[test]
fn nil_start_failed_second_hop_registers_the_target_ladder() {
    let Some(fx) = open_failing_nil_start("nil_start_failed_second_hop_registers_the_target_ladder") else { return };
    assert_eq!(
        format!("{:?}", registered(&fx.storage).migrations),
        format!("{:?}", failing_ladder()),
        "a nil-start open registers the target's full ladder"
    );
    assert_eq!(
        registered(&fx.storage).kit_id,
        KIT,
        "a nil-start open registers the target's kit id"
    );
}

#[test]
fn nil_start_failed_second_hop_keeps_the_committed_columns_and_ledger() {
    let Some(fx) = open_failing_nil_start("nil_start_failed_second_hop_keeps_the_committed_columns_and_ledger") else {
        return;
    };
    assert_eq!(
        fx.storage
            .current_schema_version_for(KIT)
            .expect("read the ledger version"),
        2,
        "the ledger holds the committed 1 -> 2 hop"
    );

    let committed_layout = vec!["id".to_string(), "label".to_string(), "note".to_string()];
    assert_eq!(
        records_columns(&registered(&fx.storage)),
        committed_layout,
        "the registered records columns are the committed 1 -> 2 layout, with no hop 2 -> 3 column"
    );
    assert_eq!(
        physical_records_columns(fx.db.url()),
        committed_layout,
        "the rolled-back 2 -> 3 hop leaves no column on the physical table"
    );
    assert_eq!(
        registered(&fx.storage).kit_id,
        KIT,
        "a nil-start open with a failed later hop registers the target's kit id"
    );
}
