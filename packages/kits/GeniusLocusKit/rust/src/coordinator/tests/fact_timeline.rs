// codechi:test zit
//! The KG fact timeline and the active-only fact recall (FT-1 to FT-4).
use super::*;
use super::support::*;

// -------------------------------------------------------------------------
// FT-1: recall_kg_fact_timeline returns active + retired facts, time-ordered.
//
// Fixture: file a fact, retire it, call recall_kg_fact_timeline with no
// entity filter.  The returned slice must contain the fact (lifecycle state
// bytes 0-5 of adjective_bitmap = 18 = State::Withdrawn, a RowState
// Cluster-B raw at/above the active upper bound) AND it must not appear in
// the active-only recall_kg_facts result (regression guard).
// -------------------------------------------------------------------------
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn ft1_fact_timeline_shows_retired_fact() {
    let (coord, h) = open_one();
    // The anchor must be a drawer that exists: a fact inherits its
    // source drawer's sensitivity, so an id resolving to nothing fails
    // the write.
    let src_ft1 = coord
        .capture(&h, cap_frame("ft1 anchor"), NOW)
        .expect("capture anchor drawer");

    // File a fact: Earth orbits Sun.
    let fact = coord
        .add_kg_fact(&h, "Earth", "orbits", "Sun", &src_ft1.id, NOW)
        .expect("add_kg_fact should succeed");

    // Before retirement: both paths show the fact.
    let active_before = coord.recall_kg_facts(&h).expect("recall_kg_facts");
    assert!(
        active_before.iter().any(|f| f.id == fact.id),
        "active recall must include the fact before retirement"
    );
    let timeline_before = coord
        .recall_kg_fact_timeline(&h, None)
        .expect("recall_kg_fact_timeline");
    assert!(
        timeline_before.iter().any(|f| f.id == fact.id),
        "timeline must include the fact before retirement"
    );

    // Retire the fact — withdraw transitions adjective_bitmap bits 0-5 to
    // State::Withdrawn raw value (18), which makes g_state_cluster = 18,
    // at/above the active upper bound (RowState Cluster B).
    coord
        .withdraw_kg_fact(&h, &fact.id, "test-actor", None, NOW + 1)
        .expect("withdraw_kg_fact should succeed");

    // After retirement: active-only recall must NOT include the fact.
    let active_after = coord.recall_kg_facts(&h).expect("recall_kg_facts after retire");
    assert!(
        !active_after.iter().any(|f| f.id == fact.id),
        "active recall must exclude the fact after retirement"
    );

    // After retirement: timeline must include it, retired (raw at/above the
    // canonical active upper bound, i.e. RowState Cluster B/C).
    let timeline_after = coord
        .recall_kg_fact_timeline(&h, None)
        .expect("recall_kg_fact_timeline after retire");
    let retired_row = timeline_after.iter().find(|f| f.id == fact.id);
    assert!(
        retired_row.is_some(),
        "timeline must contain the retired fact"
    );
    let state_cluster = (retired_row.unwrap().adjective_bitmap & 0x3F) as u8;
    assert!(
        state_cluster >= RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW,
        "retired fact must have g_state_cluster >= active upper bound ({}), got {}",
        RowState::ACTIVE_CLUSTER_UPPER_BOUND_RAW,
        state_cluster
    );
}

// -------------------------------------------------------------------------
// FT-2: recall_kg_fact_timeline entity filter returns only matching facts.
//
// Fixture: file two facts with different subjects.  Filter by subject
// substring — only the matching fact must appear in results.
// -------------------------------------------------------------------------
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn ft2_fact_timeline_entity_filter() {
    let (coord, h) = open_one();
    // The anchor must be a drawer that exists: a fact inherits its
    // source drawer's sensitivity, so an id resolving to nothing fails
    // the write.
    let src_ft2 = coord
        .capture(&h, cap_frame("ft2 anchor"), NOW)
        .expect("capture anchor drawer");

    let alice = coord
        .add_kg_fact(&h, "alice", "worksAt", "ACME", &src_ft2.id, NOW)
        .expect("add alice fact");
    let bob = coord
        .add_kg_fact(&h, "bob", "worksAt", "ACME", &src_ft2.id, NOW + 1)
        .expect("add bob fact");

    let filtered = coord
        .recall_kg_fact_timeline(&h, Some("alice"))
        .expect("recall_kg_fact_timeline with entity filter");

    let ids: Vec<&str> = filtered.iter().map(|f| f.id.as_str()).collect();
    assert!(ids.contains(&alice.id.as_str()), "alice fact must be present");
    assert!(!ids.contains(&bob.id.as_str()), "bob fact must be absent");

    // Entity filter is case-insensitive: a capitalised subject/object must
    // match a lower/upper/mixed-case entity.
    let voss = coord
        .add_kg_fact(&h, "Voss", "commands", "East Spire", &src_ft2.id, NOW + 2)
        .expect("add Voss fact");
    for needle in ["voss", "VOSS", "Voss", "spire", "EAST SPIRE"] {
        let hit = coord
            .recall_kg_fact_timeline(&h, Some(needle))
            .expect("recall with case-variant entity");
        assert!(
            hit.iter().any(|f| f.id == voss.id),
            "entity {needle:?} must match subject 'Voss' / object 'East Spire' case-insensitively"
        );
    }
}

// -------------------------------------------------------------------------
// FT-3: recall_kg_fact_timeline returns facts in filed_at ascending order.
//
// Fixture: file three facts at increasing timestamps.  The timeline must
// return them in filed_at ascending order (oldest first).
// -------------------------------------------------------------------------
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn ft3_fact_timeline_is_time_ordered() {
    let (coord, h) = open_one();
    // The anchor must be a drawer that exists: a fact inherits its
    // source drawer's sensitivity, so an id resolving to nothing fails
    // the write.
    let src_ft3 = coord
        .capture(&h, cap_frame("ft3 anchor"), NOW)
        .expect("capture anchor drawer");

    let f1 = coord
        .add_kg_fact(&h, "A", "rel", "B", &src_ft3.id, NOW)
        .expect("fact 1");
    let f2 = coord
        .add_kg_fact(&h, "B", "rel", "C", &src_ft3.id, NOW + 10)
        .expect("fact 2");
    let f3 = coord
        .add_kg_fact(&h, "C", "rel", "D", &src_ft3.id, NOW + 20)
        .expect("fact 3");

    let timeline = coord
        .recall_kg_fact_timeline(&h, None)
        .expect("recall_kg_fact_timeline");

    // Verify ascending order: each fact must appear after its predecessor.
    let pos = |id: &str| timeline.iter().position(|f| f.id == id);
    let p1 = pos(&f1.id).expect("f1 in timeline");
    let p2 = pos(&f2.id).expect("f2 in timeline");
    let p3 = pos(&f3.id).expect("f3 in timeline");
    assert!(p1 < p2 && p2 < p3, "timeline must be filed_at ascending");
}

// -------------------------------------------------------------------------
// FT-4: recall_kg_facts active-only regression guard.
//
// Retire a fact and confirm recall_kg_facts returns active count unchanged
// (only declared Cluster-A states pass the typed active-state filter).
// -------------------------------------------------------------------------
#[test]
fn ft4_recall_kg_facts_active_only_regression() {
    let (coord, h) = open_one();
    // The anchor must be a drawer that exists: a fact inherits its
    // source drawer's sensitivity, so an id resolving to nothing fails
    // the write.
    let src_ft4 = coord
        .capture(&h, cap_frame("ft4 anchor"), NOW)
        .expect("capture anchor drawer");

    let active1 = coord
        .add_kg_fact(&h, "Mars", "has_moon", "Phobos", &src_ft4.id, NOW)
        .expect("active fact 1");
    let to_retire = coord
        .add_kg_fact(&h, "Pluto", "classifiedAs", "planet", &src_ft4.id, NOW + 1)
        .expect("fact to retire");

    // Baseline: both are active.
    let baseline = coord.recall_kg_facts(&h).expect("baseline recall");
    assert_eq!(baseline.len(), 2, "baseline must have 2 active facts");

    coord
        .withdraw_kg_fact(&h, &to_retire.id, "test-actor", None, NOW + 2)
        .expect("withdraw");

    // After retirement: active recall must have exactly 1 fact.
    let active_after = coord.recall_kg_facts(&h).expect("active after retire");
    assert_eq!(active_after.len(), 1, "active recall must have 1 fact after retirement");
    assert!(
        active_after.iter().any(|f| f.id == active1.id),
        "the active fact must still appear"
    );

    // Timeline must have both.
    let timeline = coord
        .recall_kg_fact_timeline(&h, None)
        .expect("timeline");
    assert_eq!(timeline.len(), 2, "timeline must have both facts");
}
