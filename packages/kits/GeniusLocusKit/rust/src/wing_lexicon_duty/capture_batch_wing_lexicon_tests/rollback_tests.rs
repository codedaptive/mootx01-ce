// codechi:test rit
// A batch whose last drawer the write gate refuses leaves nothing behind.

use crate::{EstateCoordinator, EstateHandle};
use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, State};
use locus_kit::frames::CaptureFrame;
use persistence_kit::Storage;
use std::sync::Arc;

use super::test_support::{frame, int, open, open_sqlite, rows, text, NOW};

/// All-or-nothing: a mixed batch (fresh drawers and supersedes in two
/// wings) whose LAST drawer the write gate refuses (secret + exportable,
/// I-22) leaves no drawer, no flip or tombstone, no tunnel, no audit
/// event and no lexicon change, although every earlier drawer was already
/// written inside the transaction. Covered with a refused superseding
/// drawer last and with a refused fresh drawer last.
fn assert_mixed_batch_is_all_or_nothing(coordinator: &mut EstateCoordinator, handle: &EstateHandle, backing: &Arc<dyn Storage>) {
    let lineages: Vec<uuid::Uuid> = (0..4).map(|_| uuid::Uuid::new_v4()).collect();
    let wing = |i: usize| if i % 2 == 0 { "First" } else { "Second" };
    coordinator.capture_batch(handle, lineages.iter().enumerate()
        .map(|(i, l)| frame(&format!("seed {i} alpha"), wing(i), Some(*l))).collect(), NOW).unwrap();
    let state = |b: &Arc<dyn Storage>| {
        let mut drawers: Vec<String> = rows(b, "drawers").iter()
            .map(|r| format!("{}|{}|{:?}", text(r, "id"), int(r, "adjectiveBitmap"), r.get("tombstonedAt"))).collect();
        drawers.sort();
        (drawers, rows(b, "tunnels").len(),
         rows(b, "corpus_provider_counts").iter().map(|r| format!("{:?}", r.get("counts"))).collect::<Vec<_>>(),
         rows(b, "corpus_provider_count_references").len(),
         b.audit_log().count().unwrap())
    };
    let before = state(backing);
    let refused = |mut f: CaptureFrame| {
        f.sensitivity = AdjectiveSensitivity::Secret;
        f.exportability = AdjectiveExportability::Public;
        f
    };
    let mixed = |last: CaptureFrame| {
        let mut v = Vec::new();
        for i in 0..3 {
            v.push(frame(&format!("fresh {i} beta"), wing(i), None));
            v.push(frame(&format!("revised {i} gamma"), wing(i), Some(lineages[i])));
        }
        v.push(last);
        v
    };
    assert!(coordinator.capture_batch(handle, mixed(refused(frame("revised refused", "Second", Some(lineages[3])))), NOW + 1).is_err());
    assert_eq!(state(backing), before, "refused superseding drawer last");
    assert!(coordinator.capture_batch(handle, mixed(refused(frame("fresh refused", "Second", None))), NOW + 2).is_err());
    assert_eq!(state(backing), before, "refused fresh drawer last");
    let active = State::Active.raw_value();
    assert!(rows(backing, "drawers").iter().all(|r| int(r, "adjectiveBitmap") & 0x3f == active), "no predecessor flipped");
}

#[test]
fn a_refused_last_drawer_rolls_back_a_mixed_batch_in_memory() {
    let (mut coordinator, handle, backing) = open();
    assert_mixed_batch_is_all_or_nothing(&mut coordinator, &handle, &backing);
}

#[test]
fn a_refused_last_drawer_rolls_back_a_mixed_batch_on_sqlite() {
    let (mut coordinator, handle, backing, _dir) = open_sqlite();
    assert_mixed_batch_is_all_or_nothing(&mut coordinator, &handle, &backing);
}
