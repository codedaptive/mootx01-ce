// codechi:test rit
//! Column HLCs persist at full width, with no 40-bit truncation.

use super::*;
use super::support::*;

// ── Full-width column HLC persist round-trip (no truncation) ────
//
// Direct unit tests of `write_fed_column_hlcs` and `read_fed_column_hlcs` at
// real-magnitude physical time, proving the persisted value survives
// byte-exact. Wire-format parity is covered by the ColumnHLCMap golden test
// (`tombstone_verdict::column_hlc_map_cross_leg_golden`) and by the derived Serialize/Deserialize, which never bit-pack
// `physical_time`.

#[test]
fn gap6_column_hlc_survives_real_magnitude_persist_round_trip() {
    const TRUNCATION_CEILING: i64 = 0xFF_FFFF_FFFF; // 2^40 - 1, ~1.0995e12
    let storage = make_n1_storage();
    let row_store = storage.row_store();
    let row_id = Uuid::new_v4();

    // Real-magnitude vector, pinned for cross-port parity.
    let original = HLC { physical_time: 1_784_477_500_577, logical_count: 1, node_id: 3 };
    assert!(original.physical_time > TRUNCATION_CEILING, "test precondition: real magnitude");

    let mut entries = BTreeMap::new();
    entries.insert("note".to_string(), PackedHLC::from(original));
    write_fed_column_hlcs(&row_store, "items", &row_id, &ColumnHLCMap { entries })
        .expect("write_fed_column_hlcs");

    let read_back = read_fed_column_hlcs(&row_store, "items", &row_id).expect("side-table read");
    let entry = read_back.entries.get("note").expect("note column must be present after write");
    assert_eq!(entry.physical_time, original.physical_time,
        "physical_time must survive persist->read byte-exact, got {} expected {}",
        entry.physical_time, original.physical_time);
    assert_eq!(entry.logical_count, original.logical_count);
    assert_eq!(entry.node_id, original.node_id);
}

#[test]
fn gap6_column_hlc_distinct_from_legacy_wrapped_alias() {
    const TRUNCATION_CEILING: i64 = 0xFF_FFFF_FFFF; // 2^40 - 1, ~1.0995e12
    let storage = make_n1_storage();
    let row_store = storage.row_store();
    let row_id = Uuid::new_v4();

    // `high` is the real value; `wrapped_alias` is what a 40-bit mask would
    // collapse it to. A round trip must return `high`, not the alias.
    let high = HLC { physical_time: 1_784_477_500_577, logical_count: 1, node_id: 1 };
    let wrapped_alias = high.physical_time & TRUNCATION_CEILING;
    assert_ne!(wrapped_alias, high.physical_time, "test precondition: wrapping must actually change the value");

    let mut entries = BTreeMap::new();
    entries.insert("note".to_string(), PackedHLC::from(high));
    write_fed_column_hlcs(&row_store, "items", &row_id, &ColumnHLCMap { entries })
        .expect("write_fed_column_hlcs");

    let read_back = read_fed_column_hlcs(&row_store, "items", &row_id).expect("side-table read");
    let entry = read_back.entries.get("note").expect("note column must be present after write");
    assert_eq!(entry.physical_time, high.physical_time,
        "must read back the REAL value {}, not the legacy 40-bit-wrapped alias {}",
        high.physical_time, wrapped_alias);
    assert_ne!(entry.physical_time, wrapped_alias);
}
