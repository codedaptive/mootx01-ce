// codechi:test zit
//! Recall orders event-time ties the same at every hydration level, on both backends.

use std::sync::Arc;

use locus_kit::drawer_id_mint::set_sequential_drawer_ids;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{HydrationLevel, Ordering, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::scratch::ScratchDir;

use super::support::*;

#[test]
fn recall_tie_order_is_the_same_at_every_level() {
    let mut full_failures = Vec::new();
    let mut projected_failures = Vec::new();
    for backend in ["InMemory", "SQLite"] {
        let scratch = ScratchDir::new("recall-tie-order");
        let store: Arc<dyn DrawerStore> = match backend {
            "InMemory" => Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()),
            "SQLite" => Arc::new(SqliteDrawerStore::from_path(&scratch.file("recall.db"), NOW, None, 5.0).unwrap()),
            _ => unreachable!(),
        };
        let estate = Estate::create(store, OwnerCredentials::new("owner"), None).unwrap();
        set_sequential_drawer_ids(true);
        let captured: Vec<_> = [
            ("zeta", NOW), ("\u{e9}", NOW), ("f", NOW), ("e\u{301}", NOW),
            ("alpha", NOW), ("before", NOW - 1), ("after", NOW + 1),
        ].iter().map(|(body, event_time)| {
            let mut frame = CaptureFrame::new(*body, CaptureChannel::Typed, "notes", LatticeAnchor::udc("0"), "test", "embed-v1");
            frame.event_time = Some(*event_time);
            estate.capture(frame, NOW + 10).unwrap()
        }).collect();
        set_sequential_drawer_ids(false);
        assert!(captured[..5].windows(2).all(|pair| pair[0].id < pair[1].id), "{backend}: tie IDs must ascend in capture order");
        assert!(captured[..5].iter().all(|row| row.event_time == NOW), "{backend}: event times must tie");

        for level in [HydrationLevel::Full, HydrationLevel::Structured, HydrationLevel::BitmapOnly] {
            let failures = if level == HydrationLevel::Full { &mut full_failures } else { &mut projected_failures };
            for (ordering, limited, unlimited) in [
                (Ordering::ByEventTimeAsc, [5, 4, 3], [5, 4, 3, 2, 0, 1, 6]),
                (Ordering::ByEventTimeDesc, [6, 1, 0], [6, 1, 0, 2, 3, 4, 5]),
            ] {
                for (limit, expected) in [(3, limited.as_slice()), (100, unlimited.as_slice())] {
                    let mut frame = RecallFrame::new(vec![]);
                    frame.hydration_level = level;
                    frame.ordering = ordering;
                    frame.limit = Some(limit);
                    let mut stream = estate.recall(frame, NOW + 20);
                    let rows = if limit == 3 { stream.next_page().unwrap().rows } else { stream.collect_all() };
                    let got: Vec<_> = rows.iter().map(|row| row.id.as_str()).collect();
                    let want: Vec<_> = expected.iter().map(|&i| captured[i].id.as_str()).collect();
                    if got != want {
                        let labels: Vec<_> = got.iter().map(|id| captured.iter().find(|row| row.id == *id).map(|row| row.content.as_str()).unwrap_or("unknown id")).collect();
                        let expected_labels: Vec<_> = expected.iter().map(|&i| captured[i].content.as_str()).collect();
                        failures.push(format!("{backend} {level:?} {ordering:?} limit {limit}: got {labels:?}, expected {expected_labels:?}"));
                    }
                    for row in &rows {
                        let body = captured.iter().find(|original| original.id == row.id).unwrap();
                        let expected_content = if level == HydrationLevel::Full { body.content.as_str() } else { "" };
                        if row.content != expected_content {
                            failures.push(format!("{backend} {level:?} {ordering:?} limit {limit}: content for {} was {:?}, expected {:?}", body.content, row.content, expected_content));
                        }
                    }
                }
            }
        }
    }
    assert!(full_failures.is_empty(), "Full failures:\n{}", full_failures.join("\n"));
    assert!(projected_failures.is_empty(), "Projected failures:\n{}", projected_failures.join("\n"));
}
