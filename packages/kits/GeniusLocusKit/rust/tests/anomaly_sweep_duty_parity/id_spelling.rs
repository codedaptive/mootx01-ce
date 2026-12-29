// codechi:test rit
// The sweep reads a drawer the other port filed under its own id spelling.

use genius_locus_kit::brain::duty_queue::DutyKind;

use super::support::{capture, provision_with_storage, NOW, ROOM};

/// A drawer the other port filed is still read by the sweep: drawer ids are
/// stored in the writing port's letter case (Swift uppercase), the audit row
/// carries the UUID, and the fold asks for every spelling (LOCUSKIT_SPEC § ID
/// binding). Twin of Swift `theAnomalySweepReadsADrawerRustFiled` in
/// IDLookupBothSpellingsTests.swift.
#[test]
fn anomaly_duty_reads_a_drawer_swift_filed() {
    use std::collections::BTreeMap;
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::types::{Column, TypedValue};

    let (coord, handle, storage) = provision_with_storage();
    capture(&coord, &handle, "first drawer in the cohort room");
    let owed = coord.anomaly_sweep_owed_containers(&handle, NOW).expect("owed").expect("listed");
    coord.run_anomaly_sweep_batch(&handle, owed.len(), NOW).expect("batch");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW).expect("debt"), 0);

    // A drawer filed after the scoring, held under the id Swift writes.
    let filed = capture(&coord, &handle, "second drawer in the cohort room");
    assert_ne!(filed, filed.to_uppercase(), "the fixture id carries hex letters");
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text(filed.to_uppercase()));
    let n = storage
        .row_store()
        .update("drawers", values, &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(filed.clone())))
        .expect("rewrite id");
    assert_eq!(n, 1);
    let after = coord.anomaly_sweep_owed_containers(&handle, NOW + 1).expect("owed").expect("listed");
    assert_eq!(after.iter().map(|c| c.room.as_str()).collect::<Vec<_>>(), vec![ROOM], "the room is owed again");
}
