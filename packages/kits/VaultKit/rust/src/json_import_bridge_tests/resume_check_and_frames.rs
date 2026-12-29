// codechi:test rit
//! The resume check against the estate, the occupied-lineage lookup and the frame build.
//! Over 150 lines: the lineage-collision tests and the frame-build test share the fixture file, so they stay together.

use super::super::*;
use super::support::*;
use crate::drawer_mapping::DrawerMapping;
use crate::error::VaultKitError;
use crate::json_import_bridge::parse_utc_iso8601_ms::parse_utc_iso8601_ms;
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_operational::CaptureChannel,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    provenance::{Channel, SourceType},
};
use std::collections::HashSet;
use std::sync::Arc;
use uuid::Uuid;


#[test]
fn resume_check_finds_nothing_present_on_a_fresh_estate() {
    let (coordinator, handle) = open_estate();
    let file = fixture_file();
    let bridge = JsonImportBridge::new(Arc::clone(&coordinator));
    let present = bridge
        .present_records(&file, &handle, &HashSet::new(), None)
        .expect("no collision");
    assert!(present.is_empty());
}

#[test]
fn a_lineage_holding_different_content_names_the_first_diverging_record() {
    let (coordinator, handle) = open_estate();
    let file = fixture_file();
    for key in ["r0002", "r0003"] {
        capture_lineage(&coordinator, &handle, key, None);
    }
    let occupied: HashSet<Uuid> = [
        DrawerMapping::lineage_id("r0002"),
        DrawerMapping::lineage_id("r0003"),
    ]
    .into_iter()
    .collect();
    let bridge = JsonImportBridge::new(Arc::clone(&coordinator));
    match bridge.present_records(&file, &handle, &occupied, None) {
        Ok(_) => panic!("expected lineage-collision error"),
        Err(VaultKitError::AdapterError(message)) => {
            assert!(message.contains("record[1]"), "got: {message}");
            assert!(message.contains("\"r0002\""), "got: {message}");
            assert!(message.contains("lineage collision"), "got: {message}");
        }
        Err(other) => panic!("expected AdapterError; got {other:?}"),
    }
}

#[test]
fn occupied_covers_active_and_withdrawn() {
    let (coordinator, handle) = open_estate();
    let active = capture_lineage(&coordinator, &handle, "r0001", None);
    let withdrawn = capture_lineage(&coordinator, &handle, "r0002", None);
    coordinator
        .lock()
        .unwrap()
        .withdraw(&handle, &withdrawn.id, Some("test-withdrawal"), NOW)
        .expect("withdraw");

    let bridge = JsonImportBridge::new(Arc::clone(&coordinator));
    let file = fixture_file();
    let occupied = bridge
        .occupied_lineage_ids(&handle, &seed_lineage_ids(&file))
        .expect("lookup")
        .lineage_ids;
    assert!(occupied.contains(&active.lineage_id));
    assert!(occupied.contains(&withdrawn.lineage_id));

    // And the fixture file collides on record[0] (id r0001).
    match bridge.present_records(&file, &handle, &occupied, None) {
        Ok(_) => panic!("expected lineage-collision error against the estate"),
        Err(VaultKitError::AdapterError(message)) => {
            assert!(message.contains("record[0]"), "got: {message}");
            assert!(message.contains("\"r0001\""), "got: {message}");
        }
        Err(other) => panic!("expected AdapterError; got {other:?}"),
    }
}

#[test]
fn import_refuses_every_row_kind_collision_before_any_write() {
    for kind in [
        "active",
        "withdrawn",
        "withdrawn-restricted",
        "withdrawn-secret",
        "withdrawn-untrusted",
        "erased",
    ] {
        let (coordinator, handle) = open_estate();
        let sensitivity = match kind {
            "withdrawn-restricted" => Some(AdjectiveSensitivity::Restricted),
            "withdrawn-secret" => Some(AdjectiveSensitivity::Secret),
            _ => None,
        };
        let drawer = capture_lineage(&coordinator, &handle, "r0001", sensitivity);
        match kind {
            "withdrawn" | "withdrawn-restricted" | "withdrawn-secret" | "withdrawn-untrusted" => {
                if kind == "withdrawn-untrusted" {
                    coordinator
                        .lock()
                        .unwrap()
                        .mutate_at(
                            &handle,
                            &drawer.id,
                            locus_kit::frames::MutationKind::CorrectTrust(
                                locus_kit::adjectives::Trust::Derived,
                            ),
                            None,
                            NOW,
                        )
                        .expect("raise trust");
                }
                coordinator
                    .lock()
                    .unwrap()
                    .withdraw(&handle, &drawer.id, Some("test"), NOW)
                    .expect("withdraw");
            }
            "erased" => {
                coordinator
                    .lock()
                    .unwrap()
                    .expunge(&handle, &drawer.id, "test", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
                    .expect("expunge");
            }
            _ => {}
        }
        let result = {
            let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
            bridge.import_seed(
                &fixture_seed_path(),
                &handle,
                None,
                NOW,
                None,
                genius_locus_kit::EncodeSpeed::Foreground,
            )
        };
        match result {
            Err(VaultKitError::AdapterError(message)) => {
                assert!(message.contains("lineage collision"), "{kind}: {message}");
                assert!(message.contains("record[0]"), "{kind}: {message}");
            }
            other => panic!("{kind}: expected a lineage-collision refusal; got {other:?}"),
        }
        // Nothing else landed.
        let frame = RecallFrame {
            filter_chain: vec![Filter::Unconfirmed],
            hydration_level: HydrationLevel::Structured,
            limit: Some(100),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let believed = coordinator.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
        assert_eq!(
            believed.len(),
            if kind == "active" { 1 } else { 0 },
            "{kind}: no write before the refusal"
        );
    }
}

#[test]
fn frame_build_deterministic_file_ordered_explicit_lineage() {
    let file = fixture_file();
    let first = build_frames(&file.records, None);
    let second = build_frames(&file.records, None);

    assert_eq!(first.len(), 3);
    // Field-by-field determinism.
    for (a, b) in first.iter().zip(second.iter()) {
        assert_eq!(a.content, b.content);
        assert_eq!(a.lineage_id, b.lineage_id);
        assert_eq!(a.event_time, b.event_time);
        assert_eq!(a.wing, b.wing);
        assert_eq!(a.room, b.room);
        assert_eq!(a.kind, b.kind);
        assert_eq!(a.sensitivity, b.sensitivity);
        assert_eq!(a.exportability, b.exportability);
    }
    // File order, not sorted: r0001, r0002, r0003.
    let expected: Vec<Uuid> = ["r0001", "r0002", "r0003"]
        .iter()
        .map(|id| DrawerMapping::lineage_id(id))
        .collect();
    let got: Vec<Uuid> = first.iter().map(|f| f.lineage_id.unwrap()).collect();
    assert_eq!(got, expected);
    // Explicit event times ride through (no `now` in frames).
    assert_eq!(
        first[0].event_time,
        Some(parse_utc_iso8601_ms("2026-01-03T09:00:00Z").unwrap())
    );
    // Sentinel UDC anchor exactly as build_chroma_frame: "000".
    assert!(first.iter().all(|f| f.lattice_anchor.udc_code == "000"));
    // Import provenance stamped.
    assert!(first.iter().all(|f| f.channel == CaptureChannel::ImportedFile));
    assert!(first.iter().all(|f| f.provenance_channel == Channel::FileImport));
    assert!(first.iter().all(|f| f.source_type == SourceType::Imported));
}
