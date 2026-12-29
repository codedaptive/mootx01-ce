// codechi:test zit
// The four write methods composed across one estate.

use super::support::{anchor_drawer, open_one, NOW};

// MARK: - round-trip

/// add_kg_fact + withdraw_kg_fact + add_diary_entry + diary_entries
/// all compose correctly across a single estate.
#[test]
fn write_path_full_round_trip() {
    let (coord, handle) = open_one();
    let src = anchor_drawer(&coord, &handle).id;

    // Capture two facts.
    let f1 = coord
        .add_kg_fact(&handle, "A", "p", "B", &src, NOW)
        .expect("add f1");
    let f2 = coord
        .add_kg_fact(&handle, "C", "q", "D", &src, NOW)
        .expect("add f2");

    // Both appear in active recall.
    let active = coord.recall_kg_facts(&handle).expect("recall before withdraw");
    assert_eq!(active.len(), 2);

    // Withdraw f1; only f2 remains.
    coord.withdraw_kg_fact(&handle, &f1.id, "test-actor", None, NOW).expect("withdraw");
    let active = coord.recall_kg_facts(&handle).expect("recall after withdraw");
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id, f2.id);

    // Write two diary entries for two agents.
    coord
        .add_diary_entry(&handle, "skippy", "note 1", "gen", "m", NOW)
        .expect("diary 1");
    coord
        .add_diary_entry(&handle, "bilby", "note 2", "gen", "m", NOW)
        .expect("diary 2");

    let skippy = coord.diary_entries(&handle, "skippy", 5).expect("skippy");
    let bilby = coord.diary_entries(&handle, "bilby", 5).expect("bilby");
    assert_eq!(skippy.len(), 1);
    assert_eq!(bilby.len(), 1);
}
