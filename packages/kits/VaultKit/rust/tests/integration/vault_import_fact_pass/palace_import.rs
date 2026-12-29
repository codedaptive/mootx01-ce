use std::{path::Path, sync::{Arc, Mutex}};

use genius_locus_kit::EncodeSpeed;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;
use vault_kit::{
    mem_palace_chroma_adapter::MemPalaceImportLimits, palace_bridge::PalaceBridge, VaultBridge,
};

use super::support::{estate_with_an_owed_fact, fact_lane_pending, NOW};
use crate::palace_reimport_support::fixture_palace_root;

#[test]
fn a_palace_import_replies_with_its_facts_owed() {
    let (coord, handle) = estate_with_an_owed_fact(Arc::new(
        InMemoryStorage::with_estate(Uuid::new_v4()),
    ));
    let coord = Arc::new(Mutex::new(coord));

    PalaceBridge::new(Arc::clone(&coord))
        .import_palace(&fixture_palace_root(), &handle, NOW, None, EncodeSpeed::Foreground)
        .expect("palace import");

    assert_eq!(fact_lane_pending(&coord.lock().unwrap(), &handle), 1);
    assert!(coord
        .lock()
        .unwrap()
        .diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts")
        .iter()
        .any(|receipt| receipt.entry.contains("\"operation\":\"palace-bridge-import\"")));
    coord.lock().unwrap().encode_owed_fact_vectors(&handle, NOW).expect("pay fact debt");
    assert_eq!(fact_lane_pending(&coord.lock().unwrap(), &handle), 0);
}

#[test]
fn a_palace_import_queues_its_drawers_before_it_replies() {
    let (coord, handle) = estate_with_an_owed_fact(Arc::new(
        InMemoryStorage::with_estate(Uuid::new_v4()),
    ));
    let coord = Arc::new(Mutex::new(coord));
    let report = PalaceBridge::new(Arc::clone(&coord))
        .import_palace(&fixture_palace_root(), &handle, NOW, None, EncodeSpeed::Foreground)
        .expect("palace import");
    assert_eq!(report.enqueued_for_encode, 7);
    coord.lock().unwrap().await_encode_drain(&handle).expect("drain");
    let (_, jobs, _, _) = coord
        .lock()
        .unwrap()
        .sweep_reindex_missing(&handle, None, NOW)
        .expect("sweep")
        .expect("mounted corpus");
    assert!(jobs.is_empty(), "all fixture drawers are indexed or queued");

    let reimport = PalaceBridge::new(Arc::clone(&coord))
        .import_palace(&fixture_palace_root(), &handle, NOW, None, EncodeSpeed::Foreground)
        .expect("unchanged palace reimport");
    assert_eq!(reimport.enqueued_for_encode, 0);
}

#[test]
fn a_palace_import_retry_after_an_abort_queues_the_drawers_the_first_try_wrote() {
    let (coord, handle) = estate_with_an_owed_fact(Arc::new(
        InMemoryStorage::with_estate(Uuid::new_v4()),
    ));
    let coord = Arc::new(Mutex::new(coord));
    let palace = fixture_palace_root();
    let error = PalaceBridge::with_limits(
        Arc::clone(&coord),
        MemPalaceImportLimits {
            max_import_rows: 39,
            ..MemPalaceImportLimits::default()
        },
    )
    .import_palace(&palace, &handle, NOW, None, EncodeSpeed::Foreground)
    .expect_err("the row cap must abort the import")
    .to_string();
    assert!(error.contains("max_import_rows"), "{error}");
    assert!(error.contains("40 SQLite rows"), "{error}");
    let drawers = coord
        .lock()
        .unwrap()
        .recall(
            &handle,
            RecallFrame {
                filter_chain: vec![Filter::Unconfirmed],
                hydration_level: HydrationLevel::Full,
                limit: Some(100),
                ordering: Ordering::ByEventTimeDesc,
                as_of: None,
                trace_limit: None,
            },
            NOW,
        )
        .expect("read drawers after abort");
    assert!(!drawers.is_empty(), "the aborted import wrote drawers");

    let retry = PalaceBridge::new(Arc::clone(&coord))
        .import_palace(&palace, &handle, NOW, None, EncodeSpeed::Foreground)
        .expect("retry palace import");
    assert_eq!(retry.enqueued_for_encode, 7);

    let reimport = PalaceBridge::new(Arc::clone(&coord))
        .import_palace(&palace, &handle, NOW, None, EncodeSpeed::Foreground)
        .expect("unchanged palace reimport");
    assert_eq!(reimport.enqueued_for_encode, 0);
}

#[test]
fn an_aborted_palace_import_leaves_owed_facts_unpaid() {
    let (coord, handle) = estate_with_an_owed_fact(Arc::new(
        InMemoryStorage::with_estate(Uuid::new_v4()),
    ));
    let coord = Arc::new(Mutex::new(coord));

    let message = PalaceBridge::with_limits(
        Arc::clone(&coord),
        MemPalaceImportLimits {
            max_import_rows: 39,
            ..MemPalaceImportLimits::default()
        },
    )
    .import_palace(
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../Tests/VaultKitTests/Fixtures/mempalace"
        )),
        &handle,
        NOW,
        None,
        genius_locus_kit::EncodeSpeed::Foreground,
    )
    .expect_err("the row cap must reject this palace")
    .to_string();
    assert!(message.contains("max_import_rows"), "{message}");
    assert!(message.contains("SQLite rows"), "{message}");
    assert!(
        message.contains("40"),
        "the breach must occur on a knowledge-graph row, not in chroma: {message}"
    );

    assert_eq!(
        fact_lane_pending(&coord.lock().unwrap(), &handle),
        1,
        "an aborted import leaves the owed fact unpaid"
    );
}
