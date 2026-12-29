// codechi:test zut
//! The `drawerIndexRebuilt` resume rule. The step walks the content ids in
//! training order (filedAt, content bytes, then id with ASCII case folded),
//! not id order, and checkpoints the last id of each committed batch. A
//! resume must start right after that id in the same list.

use super::rebuild_resume_index;

/// A training order that is neither id order nor its reverse, with ids in
/// both cases, so the fixture covers case folding.
const TRAINING_ORDER: [&str; 6] = [
    "c3000000-0000-4000-8000-000000000001",
    "1a000000-0000-4000-8000-000000000002",
    "F7000000-0000-4000-8000-000000000003",
    "05000000-0000-4000-8000-000000000004",
    "a9000000-0000-4000-8000-000000000005",
    "3E000000-0000-4000-8000-000000000006",
];

fn ids() -> Vec<String> {
    TRAINING_ORDER.iter().map(|s| s.to_string()).collect()
}

#[test]
fn resume_covers_list_exactly_once() {
    let ids = ids();
    for k in 1..=ids.len() {
        // The run committed ids[0..k] and checkpointed ids[k-1].
        let mut processed: Vec<String> = ids[..k].to_vec();
        let resume_from = rebuild_resume_index(&ids, Some(&ids[k - 1])).expect("cursor found");
        processed.extend_from_slice(&ids[resume_from..]);
        assert_eq!(processed, ids, "interrupted after {k} rows");
    }
}

#[test]
fn no_cursor_starts_at_zero() {
    assert_eq!(rebuild_resume_index(&ids(), None), Some(0));
}

#[test]
fn missing_cursor_has_no_position() {
    let absent = "dd000000-0000-4000-8000-000000000009";
    // The same id in the other case is a different stored id: refused too.
    let other_case = "C3000000-0000-4000-8000-000000000001";
    for (list, cursor) in [(ids(), absent), (ids(), other_case), (Vec::new(), absent)] {
        assert_eq!(rebuild_resume_index(&list, Some(cursor)), None);
    }
}
