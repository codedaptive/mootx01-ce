// codechi:test zit
//! `tombstone_wins` against local column HLCs, and the ColumnHLCMap wire golden.

use super::*;
use super::support::*;

// ── tombstone_wins ───────────────────────────────────────────────────────

/// Empty local column HLCs → tombstone wins unconditionally.
#[test]
fn tombstone_wins_empty_local_map() {
    assert!(
        tombstone_wins(hlc(100, 0, 1), &ColumnHLCMap::default()),
        "tombstone must win when local column HLC map is empty"
    );
}

/// Tombstone HLC >= all local column HLCs → tombstone wins.
#[test]
fn tombstone_wins_when_hlc_ge_all_columns() {
    let local = col_map(&[
        ("title", hlc(100, 0, 1)),
        ("body",  hlc(80,  0, 1)),
    ]);
    // Tombstone at T=100 equals the highest column HLC (>= semantics).
    assert!(
        tombstone_wins(hlc(100, 0, 1), &local),
        "tombstone at T=100 must beat all local columns (max local HLC = 100, >= semantics)"
    );
    // Tombstone at T=200 clearly beats all.
    assert!(
        tombstone_wins(hlc(200, 0, 1), &local),
        "tombstone at T=200 must beat all local columns"
    );
}

/// One local column HLC strictly greater than tombstone → tombstone loses.
/// This is the "edit-beats-delete" case: the row was edited after the delete.
#[test]
fn tombstone_loses_when_one_column_newer() {
    let local = col_map(&[
        ("title", hlc(50,  0, 1)),
        ("body",  hlc(200, 0, 1)), // newer than tombstone
    ]);
    // Tombstone at T=100 loses because "body" is at T=200.
    assert!(
        !tombstone_wins(hlc(100, 0, 1), &local),
        "tombstone must lose when one local column (body at T=200) is newer"
    );
}

/// All local columns equal to tombstone HLC — tombstone wins (>= semantics).
#[test]
fn tombstone_wins_on_exact_tie() {
    let tie = hlc(100, 0, 1);
    let local = col_map(&[("title", tie), ("body", tie)]);
    assert!(
        tombstone_wins(tie, &local),
        "tombstone must win on exact tie with all columns (>= semantics)"
    );
}

// ── cross-leg golden (ColumnHLCMap wire format) ──────────────────────────

/// Verify that the Rust decoder accepts the ColumnHLCMap JSON golden that
/// both ports pin. The golden holds colA (physical 100, logical 0,
/// node 1) and colB (physical 200, logical 5, node 3). Keys sort
/// alphabetically, matching BTreeMap serialisation, so "colA" comes first.
#[test]
fn column_hlc_map_cross_leg_golden() {
    let golden = r#"{"entries":{"colA":{"physicalTime":100,"logicalCount":0,"nodeID":1},"colB":{"physicalTime":200,"logicalCount":5,"nodeID":3}}}"#;
    let map: ColumnHLCMap = serde_json::from_str(golden)
        .expect("Rust must decode Swift-golden ColumnHLCMap JSON");

    let col_a = map.entries.get("colA").expect("colA must be present");
    let col_b = map.entries.get("colB").expect("colB must be present");
    assert_eq!(col_a.physical_time, 100, "colA physical_time");
    assert_eq!(col_a.logical_count, 0,   "colA logical_count");
    assert_eq!(col_a.node_id, 1,          "colA node_id");
    assert_eq!(col_b.physical_time, 200, "colB physical_time");
    assert_eq!(col_b.logical_count, 5,   "colB logical_count");
    assert_eq!(col_b.node_id, 3,          "colB node_id");

    // Round-trip: Rust output must be byte-identical to the golden.
    let encoded = serde_json::to_string(&map).expect("Rust must encode ColumnHLCMap");
    assert_eq!(
        encoded, golden,
        "Rust-encoded ColumnHLCMap must be byte-identical to the Swift golden"
    );
}
