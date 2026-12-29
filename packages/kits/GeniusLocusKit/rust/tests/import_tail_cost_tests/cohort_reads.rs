// codechi:test zit
use super::support::{env, file, texts, wing_id, NOW};

/// Rows read from `drawers` by one wing-LSA build of a three-source wing.
fn lsa_build_reads(other_wing_drawers: usize) -> (usize, usize) {
    let mut env = env();
    file(&mut env, "small", "notes", &texts("small", 3));
    file(&mut env, "large", "notes", &texts("large", other_wing_drawers));
    let small = wing_id(&env, "small");
    let mut report = None;
    let reads = env.reads.measure(|| {
        report = Some(env.coordinator.rebuild_wing_lsa(&env.handle, &small, NOW, 10_000_000).unwrap());
    });
    assert_eq!(report.unwrap().requested, 3, "the cohort is the small wing's three sources");
    reads
}

#[test]
fn wing_lsa_cohort_reads_its_own_wing_not_the_estate() {
    let (_, rows_beside_one) = lsa_build_reads(1);
    let (_, rows_beside_two) = lsa_build_reads(2);
    assert_eq!(rows_beside_one, rows_beside_two,
        "drawer rows read for a three-source wing must not grow with another wing's size");
    assert!(rows_beside_one <= 4 * 3, "four indexed reads of three rows at most; read {rows_beside_one}");
}

/// Queries of `drawers` made by the import tail for one touched wing while
/// another, untouched wing holds `other_rooms` rooms.
fn tail_reads(other_rooms: usize) -> usize {
    let mut env = env();
    let touched = file(&mut env, "touched", "notes", &texts("touched", 4));
    for room in 0..other_rooms { file(&mut env, "untouched", &format!("room-{room}"), &texts("untouched", 3)); }
    let mut report = None;
    let (calls, _) = env.reads.measure(|| {
        report = Some(env.coordinator.rebuild_derived_signals(&env.handle, Some(&touched), None,
            &["lsa".into(), "lexicon".into()], false, None, NOW).unwrap());
    });
    assert_eq!(report.unwrap().touched_wings, vec![wing_id(&env, "touched")]);
    calls
}

#[test]
fn import_topic_pass_visits_only_the_touched_wings_rooms() {
    // One versus two unrelated rooms detects even one extra drawer query per
    // unrelated room; more rooms add setup but no new equality boundary.
    assert_eq!(tail_reads(1), tail_reads(2),
        "the tail's drawer queries must not grow with the rooms of a wing the import did not touch");
}
