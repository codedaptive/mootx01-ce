// codechi:test zit
use super::support::{drawer_with, open_store, test_node_names};

// --- rebuild_room tightens after bit-clearing ---

#[test]
fn rebuild_room_replaces_with_active_set_or_and_and() {
    let store = open_store();
    // Pretend the aggregate has stale bits.
    store.or_in("w", "r", 0xFF, 0xFF, 0xFF, 1).unwrap();
    // Actual active set: one drawer with adj=0b0001, op=0b1010.
    let actives = [drawer_with("w", "r", 0b0001, 0b1010, 0)];
    let acc = store.rebuild_room("w", "r", &actives, 2).unwrap();
    assert_eq!(acc.adjective, 0b0001);
    assert_eq!(acc.operational, 0b1010);
    // AND of a single drawer = the drawer's own bitmap.
    assert_eq!(acc.operational_and, 0b1010);
    assert_eq!(acc.provenance, 0);
    let stored = store.get("w", "r").unwrap().unwrap();
    assert_eq!(stored, acc);
}

#[test]
fn rebuild_room_two_drawers_or_and_and() {
    let store = open_store();
    let actives = [
        drawer_with("w", "r", 0, 0b1100, 0),
        drawer_with("w", "r", 0, 0b1010, 0),
    ];
    let acc = store.rebuild_room("w", "r", &actives, 1).unwrap();
    // OR: 0b1100 | 0b1010 = 0b1110
    assert_eq!(acc.operational, 0b1110);
    // AND: 0b1100 & 0b1010 = 0b1000
    assert_eq!(acc.operational_and, 0b1000);
}

// --- roll_up_wing reconstructs the wing OR/AND ---

#[test]
fn roll_up_wing_ors_and_ands_room_level_rows() {
    let store = open_store();
    // Room rA: operational=0b1100, rB: operational=0b1010
    store.or_in("w", "rA", 0b0001, 0b1100, 0, 1).unwrap();
    store.or_in("w", "rB", 0b0010, 0b1010, 0, 2).unwrap();
    // Corrupt the wing-rollup row to verify roll_up_wing recomputes it.
    store.or_in("w", "", 0xF0, 0xFF, 0, 3).unwrap();
    let rollup = store.roll_up_wing("w", 4).unwrap();
    // OR: 0b0001 | 0b0010 = 0b0011
    assert_eq!(rollup.adjective, 0b0011);
    // operational OR: 0b1100 | 0b1010 = 0b1110
    assert_eq!(rollup.operational, 0b1110);
    // operational AND: room_rA.operational_and & room_rB.operational_and
    // room_rA.operational_and = -1 & 0b1100 = 0b1100
    // room_rB.operational_and = -1 & 0b1010 = 0b1010
    // wing AND = 0b1100 & 0b1010 = 0b1000
    assert_eq!(rollup.operational_and, 0b1000);
}

// --- rebuild_all covers every container ---

#[test]
fn rebuild_all_covers_every_container_and_rolls_up_wings() {
    let store = open_store();
    let actives = vec![
        drawer_with("w1", "rA", 0b0001, 0b1111, 0),
        drawer_with("w1", "rB", 0b0010, 0b1110, 0),
        drawer_with("w2", "rC", 0b0100, 0b1100, 0),
    ];
    let names = test_node_names(&actives);
    store.rebuild_all(&actives, &names, 10).unwrap();

    assert_eq!(store.get("w1", "rA").unwrap().unwrap().adjective, 0b0001);
    assert_eq!(store.get("w1", "rB").unwrap().unwrap().adjective, 0b0010);
    assert_eq!(store.get("w2", "rC").unwrap().unwrap().adjective, 0b0100);
    // Wing OR rollups.
    assert_eq!(store.get("w1", "").unwrap().unwrap().adjective, 0b0011);
    assert_eq!(store.get("w2", "").unwrap().unwrap().adjective, 0b0100);
    // AND: rA.operational_and = 0b1111, rB.operational_and = 0b1110
    assert_eq!(store.get("w1", "rA").unwrap().unwrap().operational_and, 0b1111);
    assert_eq!(store.get("w1", "rB").unwrap().unwrap().operational_and, 0b1110);
    // Wing AND = 0b1111 & 0b1110 = 0b1110
    assert_eq!(store.get("w1", "").unwrap().unwrap().operational_and, 0b1110);
    assert_eq!(store.get("w2", "rC").unwrap().unwrap().operational_and, 0b1100);
    assert_eq!(store.get("w2", "").unwrap().unwrap().operational_and, 0b1100);
}
