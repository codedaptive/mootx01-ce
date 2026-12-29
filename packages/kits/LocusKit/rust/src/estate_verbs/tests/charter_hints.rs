// codechi:test zit
use super::support::*;

// --- Recall hygiene: hint drawers are normal content ---

/// Hint drawers seeded at provision (in the AI_Charter_Hint room) are normal
/// drawers. Recall with CurrentlyBelieve returns them like any other drawer.
///
/// After seeding one charter wing and capturing two content drawers, recall
/// (CurrentlyBelieve) returns three rows: the one hint drawer and both content
/// drawers.
#[test]
fn recall_includes_hint_drawers_as_normal_content() {
    let estate = make_estate();
    let now = 1_700_000_000_i64;

    // Seed one wing — produces a hint drawer in room "AI_Charter_Hint".
    estate
        .seed_wing("Agentic Memory", "AI observations and inferences.", "test-model", now)
        .expect("seed_wing must succeed");

    // Capture two content drawers in a normal room.
    let content_a = basic_capture(&estate, "content alpha — hint test", "hygiene-room");
    let content_b = basic_capture(&estate, "content beta — hint test", "hygiene-room");

    // Recall with CurrentlyBelieve; hint drawers are recallable like any other drawer.
    let frame = RecallFrame::new(vec![Filter::CurrentlyBelieve]);
    let rows = estate.recall(frame, now + 10).collect_all();

    // All three drawers (1 hint + 2 content) must be in recall results.
    let hint_hits: Vec<_> = rows
        .iter()
        .filter(|d| d.added_by == crate::default_wings::HINT_ADDED_BY)
        .collect();
    assert_eq!(
        hint_hits.len(),
        1,
        "recall must include the 1 hint drawer; got {}",
        hint_hits.len()
    );

    // The content drawers must also be returned.
    let content_ids: std::collections::HashSet<&str> =
        rows.iter().map(|d| d.id.as_str()).collect();
    assert!(
        content_ids.contains(content_a.id.as_str()),
        "recall must return content drawer A"
    );
    assert!(
        content_ids.contains(content_b.id.as_str()),
        "recall must return content drawer B"
    );

    // Total: 1 hint + 2 content drawers.
    assert_eq!(
        rows.len(),
        3,
        "recall must return 3 drawers (1 hint + 2 content); got {}",
        rows.len()
    );
}

/// Hint drawers are accessible via both recall and store reads.
#[test]
fn hint_drawers_present_in_both_recall_and_store() {
    let estate = make_estate();
    let now = 1_700_000_000_i64;

    // Seed two wings → two hint drawers in "AI_Charter_Hint".
    estate
        .seed_wing("Wing One", "First wing hint.", "test-model", now)
        .expect("seed_wing one");
    estate
        .seed_wing("Wing Two", "Second wing hint.", "test-model", now + 1)
        .expect("seed_wing two");

    // Capture one content drawer.
    let _content = basic_capture(&estate, "user content — hint presence test", "content-room");

    // Recall returns hint drawers like any other drawer.
    let frame = RecallFrame::new(vec![Filter::CurrentlyBelieve]);
    let recall_rows = estate.recall(frame, now + 10).collect_all();
    let recalled_hints: Vec<_> = recall_rows
        .iter()
        .filter(|d| d.added_by == crate::default_wings::HINT_ADDED_BY)
        .collect();
    assert_eq!(
        recalled_hints.len(),
        2,
        "recall must include both hint drawers; got {}",
        recalled_hints.len()
    );

    // Hint drawers also exist in the raw store.
    let all_drawers = estate
        .store
        .all_drawers_bounded(None)
        .expect("all_drawers_bounded must succeed");
    let stored_hints: Vec<_> = all_drawers
        .iter()
        .filter(|d| d.added_by == crate::default_wings::HINT_ADDED_BY)
        .collect();
    assert_eq!(
        stored_hints.len(),
        2,
        "store must contain both hint drawers; got {}",
        stored_hints.len()
    );
}

/// Roster-wing charters must carry the fixed charter id and the fixed
/// 2000-01-01 filing instant. Failure mode this discriminates: with random
/// UUIDs or caller-now stamps on a roster wing, both assertions fail, and
/// same-recipe estates rank differently. A non-roster wing keeps the
/// ordinary random id + caller now.
#[test]
fn roster_charters_carry_sentinel_identity() {
    let estate = make_estate();
    let now = 1_700_000_000_i64;

    // Roster wing (index 0 in DEFAULT_WINGS): fixed identity.
    let roster = &crate::default_wings::DEFAULT_WINGS[0];
    let d = estate
        .seed_wing(roster.name, roster.hint, "test-model", now)
        .expect("seed roster wing");
    assert_eq!(d.id, crate::default_wings::charter_drawer_id(0));
    assert_eq!(d.filed_at, crate::default_wings::CHARTER_SEED_UNIX_MS);

    // Non-roster wing: ordinary identity (random id, caller now).
    let custom = estate
        .seed_wing("Custom Wing", "Custom hint.", "test-model", now)
        .expect("seed custom wing");
    assert_ne!(custom.id, crate::default_wings::charter_drawer_id(0));
    assert_eq!(custom.filed_at, now);
}
