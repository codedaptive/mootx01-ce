// codechi:test zit
use super::*;
use super::support::open_store;

// --- get / or_in maintenance ---

#[test]
fn get_on_unknown_container_returns_none() {
    let store = open_store();
    assert_eq!(store.get("study", "notes").unwrap(), None);
}

#[test]
fn or_in_creates_room_and_wing_rollup_rows() {
    let store = open_store();
    // operational=0b010 → operational_and = 0b010 (AND-in the actual value)
    store
        .or_in("study", "notes", 0b001, 0b010, 0b100, 100)
        .unwrap();

    let room_fp = store.get("study", "notes").unwrap().unwrap();
    assert_eq!(room_fp.adjective, 0b001);
    assert_eq!(room_fp.operational, 0b010);
    assert_eq!(room_fp.provenance, 0b100);
    // AND was seeded with -1 (ZERO.operational_and) AND-ed with 0b010.
    assert_eq!(room_fp.operational_and, 0b010);

    let wing_fp = store.get("study", "").unwrap().unwrap();
    assert_eq!(wing_fp, room_fp);
}

#[test]
fn or_in_is_monotone_over_repeated_calls() {
    let store = open_store();
    store.or_in("w", "r", 0b001, 0xFF, 0, 1).unwrap();
    store.or_in("w", "r", 0b010, 0xFE, 0, 2).unwrap();
    store.or_in("w", "r", 0b100, 0xFC, 0, 3).unwrap();
    let fp = store.get("w", "r").unwrap().unwrap();
    assert_eq!(fp.adjective, 0b111);
    // OR: 0xFF | 0xFE | 0xFC = 0xFF
    assert_eq!(fp.operational, 0xFF);
    // AND: -1 & 0xFF & 0xFE & 0xFC = 0xFC
    assert_eq!(fp.operational_and, 0xFC);
}

// --- and_in_operational ---

#[test]
fn and_in_operational_lowers_the_and_aggregate() {
    let store = open_store();
    // Seed a room with all-ones operational.
    store.or_in("w", "r", 0, -1, 0, 1).unwrap();
    let before = store.get("w", "r").unwrap().unwrap();
    assert_eq!(before.operational_and, -1);

    // AND-in a value with bit 19 clear.
    let bit19 = 1i64 << 19;
    store
        .and_in_operational("w", "r", !bit19, 2)
        .unwrap();
    let after = store.get("w", "r").unwrap().unwrap();
    assert_eq!(after.operational_and & bit19, 0,
               "bit 19 must be cleared in operationalAND after and_in_operational");
    // OR fields are unchanged.
    assert_eq!(after.operational, before.operational);
}

// --- room_level_entries excludes the wing-rollup row ---

#[test]
fn room_level_entries_excludes_rollup_rows() {
    let store = open_store();
    store.or_in("w1", "rA", 0b001, 0, 0, 1).unwrap();
    store.or_in("w1", "rB", 0b010, 0, 0, 2).unwrap();
    store.or_in("w2", "rC", 0b100, 0, 0, 3).unwrap();

    let entries = store.room_level_entries().unwrap();
    assert_eq!(entries.len(), 3);
    for e in &entries {
        assert_ne!(e.room, ContainerFingerprintStore::WING_ROLLUP_ROOM);
    }
    // Sorted by wing ascending: w1, w1, w2.
    assert_eq!(entries[0].wing, "w1");
    assert_eq!(entries[1].wing, "w1");
    assert_eq!(entries[2].wing, "w2");
}
