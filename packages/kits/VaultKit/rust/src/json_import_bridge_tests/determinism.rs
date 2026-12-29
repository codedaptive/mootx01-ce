// codechi:test rit
//! The determinism harness: zero writes, collisions and identical inventories.
//! Over 150 lines: checks (a) to (c) are one harness; (d), the export step, sits inside (c), so they stay together.

use super::super::*;
use super::support::*;
use super::support_determinism::*;
use crate::drawer_mapping::DrawerMapping;
use crate::error::VaultKitError;
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
};
use std::sync::Arc;


#[test]
fn json_import_determinism_malformed_zero_writes() {
    let (coordinator, handle) = open_estate();
    let path_guard = temp_seed_file("{malformed");
    let path = path_guard.path();
    let result = {
        let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
        bridge.import_seed(
            path,
            &handle,
            None,
            NOW,
            None,
            genius_locus_kit::EncodeSpeed::Foreground,
        )
    };
    assert!(
        matches!(result, Err(VaultKitError::SeedFileInvalid(_))),
        "a malformed seed must error; a stub that succeeds would hide missing validation"
    );

    let frame = RecallFrame {
        filter_chain: vec![Filter::Unconfirmed],
        hydration_level: HydrationLevel::Structured,
        limit: Some(10),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coordinator.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    assert!(drawers.is_empty(), "zero writes on a malformed seed");
}

#[test]
fn json_import_determinism_collision_hard_error() {
    let (coordinator, handle) = open_estate();
    let mut occupying = CaptureFrame::new(
        "occupies d1",
        CaptureChannel::ImportedFile,
        "rm",
        LatticeAnchor::udc("000"),
        "harness",
        "no-embedding",
    );
    occupying.lineage_id = Some(DrawerMapping::lineage_id("d1"));
    coordinator
        .lock()
        .unwrap()
        .capture(&handle, occupying, NOW)
        .expect("capture");
    let path_guard = temp_seed_file(DETERMINISM_SEED);
    let path = path_guard.path();
    let result = {
        let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
        bridge.import_seed(
            path,
            &handle,
            None,
            NOW,
            None,
            genius_locus_kit::EncodeSpeed::Foreground,
        )
    };
    match result {
        Err(VaultKitError::AdapterError(message)) => {
            assert!(
                message.contains("\"d1\"") && message.contains("lineage collision"),
                "a collision MUST be a hard error naming the colliding id; got: {message}"
            );
        }
        other => panic!("expected collision AdapterError; got {other:?}"),
    }
}

// (c) Double-run determinism + the cross-port inventory artifact (d).
#[test]
fn json_import_determinism_double_run_inventory_identical() {
    let path_guard = temp_seed_file(DETERMINISM_SEED);
    let path = path_guard.path();
    let mut inventories: Vec<String> = Vec::new();
    for _ in 0..2 {
        let (coordinator, handle) = open_estate();
        let report = {
            let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
            bridge
                .import_seed(
                    path,
                    &handle,
                    None,
                    NOW,
                    None,
                    genius_locus_kit::EncodeSpeed::Foreground,
                )
                .expect("import succeeds")
        };
        assert_eq!(report.drawers_written, 4);
        assert_eq!(report.facts_written, 2);
        assert_eq!(report.tunnels_created, 2);
        inventories.push(canonical_inventory(&coordinator.lock().unwrap(), &handle));
    }
    assert_eq!(
        inventories[0], inventories[1],
        "same seed, fresh estates → byte-identical inventories"
    );
    // The inventory is meaningfully populated — a stub writing an
    // empty file must fail here, not pass silently.
    assert_eq!(
        inventories[0].lines().count(),
        8,
        "inventory must carry 4 drawers + 2 facts + 2 tunnels"
    );

    // (d) Export for the script's cross-port byte comparison.
    if let Ok(out_path) = std::env::var("JI_INVENTORY_OUT") {
        std::fs::write(&out_path, &inventories[0]).expect("inventory writable");
    }
}

#[test]
fn default_wing_fills_only_records_omitting_wing() {
    let file = fixture_file();
    let frames = build_frames(&file.records, Some("SeedWing"));
    // r0001 and r0003 carry explicit "Benchmark"; r0002 omits wing.
    assert_eq!(frames[0].wing.as_deref(), Some("Benchmark"));
    assert_eq!(frames[1].wing.as_deref(), Some("SeedWing"));
    assert_eq!(frames[2].wing.as_deref(), Some("Benchmark"));

    // With no default wing, the omitted record's frame carries None
    // (the estate default wing applies at capture).
    let bare = build_frames(&file.records, None);
    assert_eq!(bare[1].wing, None);
}
