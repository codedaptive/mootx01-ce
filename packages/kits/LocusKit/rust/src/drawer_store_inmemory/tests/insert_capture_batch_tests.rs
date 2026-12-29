// codechi:test rit
//! `insert_capture_batch`: a mixed batch written in input order, and its non-empty field checks.
use super::*;

/// `insert_capture_batch` writes a mixed batch in input order in one
/// transaction: a fresh drawer, a drawer superseding a stored head, and
/// a second frame of a lineage first written in the batch, each capture
/// and flip drawn in that order.
#[test]
fn insert_capture_batch_writes_a_mixed_batch_in_input_order() {
    let store = open_store();
    let head = sample_drawer("batch-head", "w", "kitchen", "first version");
    store.add_drawer(&head, NOW).unwrap();
    let other = sample_drawer("batch-other", "w", "kitchen", "unrelated note");
    let mut successor = sample_drawer("batch-successor", "w", "kitchen", "second version");
    successor.lineage_id = head.lineage_id;
    let mut again = sample_drawer("batch-again", "w", "kitchen", "third version");
    again.lineage_id = head.lineage_id;
    store.insert_capture_batch(&[other.clone(), successor.clone(), again.clone()], NOW).unwrap();
    let state = |id: &str| store.get_drawer(id).unwrap().unwrap().adjective_bitmap & 0x3F;
    assert_eq!(state(&head.id), State::Superseded.raw_value());
    assert_eq!(state(&successor.id), State::Superseded.raw_value(), "the in-batch revision superseded");
    assert_eq!(state(&again.id), State::Active.raw_value());
    assert_eq!(state(&other.id), State::Active.raw_value());
    // Audit in HLC order: capture other, capture successor, flip head,
    // capture again, flip successor.
    let audit = store.storage().audit_log();
    let mut events = Vec::new();
    for d in [&head, &other, &successor, &again] {
        events.extend(audit.events_for_row(Uuid::parse_str(&d.id).unwrap()).unwrap());
    }
    events.sort_by(|a, b| a.hlc.cmp(&b.hlc));
    let order: Vec<(String, String)> = events.iter().skip(1).map(|e| (e.row_id.to_string(), e.verb.clone())).collect();
    let row = |d: &Drawer| Uuid::parse_str(&d.id).unwrap().to_string();
    assert_eq!(order, vec![
        (row(&other), "capture".to_string()),
        (row(&successor), "capture".to_string()),
        (row(&head), "supersede".to_string()),
        (row(&again), "capture".to_string()),
        (row(&successor), "supersede".to_string()),
    ]);
}

/// `insert_capture_batch` applies `add_drawer`'s non-empty field checks
/// before any write.
#[test]
fn insert_capture_batch_rejects_an_empty_required_field() {
    let store = open_store();
    let good = sample_drawer("batch-good", "w", "kitchen", "fine content");
    let mut empty = sample_drawer("batch-empty", "w", "kitchen", "x");
    empty.content = String::new();
    assert!(matches!(store.insert_capture_batch(&[good.clone(), empty], NOW), Err(LocusKitError::InvalidContent(_))));
    assert!(store.get_drawer(&good.id).unwrap().is_none(), "nothing written");
}
