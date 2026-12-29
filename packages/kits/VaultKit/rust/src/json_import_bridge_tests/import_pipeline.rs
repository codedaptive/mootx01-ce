// codechi:test rit
//! The import pipeline: windowed write, relationships and zero writes on refusal.
//! Over 150 lines: the four tests share open_estate(); three call import_seed, the two-window test calls import_seed_windowed.

use super::super::*;
use super::support::*;
use crate::drawer_mapping::DrawerMapping;
use crate::error::VaultKitError;
use crate::json_import_bridge::parse_utc_iso8601_ms::parse_utc_iso8601_ms;
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
    tunnel_operational::TunnelKind,
};
use std::sync::Arc;


#[test]
fn fixture_round_trip_lands_exact_counts() {
    let (coordinator, handle) = open_estate();
    let report = {
        let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
        bridge
            .import_seed(
                &fixture_seed_path(),
                &handle,
                None,
                NOW,
                None,
                genius_locus_kit::EncodeSpeed::Foreground,
            )
            .expect("import succeeds")
    };

    assert_eq!(report.seed_name, "fixture-valid-seed");
    assert_eq!(report.drawers_written, 3);
    assert_eq!(report.facts_written, 2);
    assert_eq!(report.tunnels_created, 2);

    // Drawers landed with explicit event times (not `now`).
    let frame = RecallFrame {
        filter_chain: vec![Filter::Unconfirmed],
        hydration_level: HydrationLevel::Full,
        limit: Some(100),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coordinator.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    assert_eq!(drawers.len(), 3);
    let r1 = drawers
        .iter()
        .find(|d| d.lineage_id == DrawerMapping::lineage_id("r0001"))
        .expect("r0001 present");
    assert_eq!(
        r1.event_time,
        parse_utc_iso8601_ms("2026-01-03T09:00:00Z").unwrap()
    );

    let facts = coordinator.lock().unwrap().recall_kg_facts(&handle).expect("facts");
    assert_eq!(facts.len(), 2);
    let thursday = facts
        .iter()
        .find(|f| f.object == "Thursday")
        .expect("Thursday fact");
    assert_eq!(thursday.source_drawer_id, r1.id);
    assert_eq!(thursday.subject, "planning meeting");

    // Tunnels landed with the explicit label; the unlabeled one's
    // source (r0002) lands in the estate DEFAULT wing, so only the
    // Benchmark-sourced supersedes tunnel is asserted by wing here.
    let benchmark_tunnels = stored_tunnels(&coordinator, &handle, "Benchmark");
    assert!(benchmark_tunnels
        .iter()
        .any(|t| t.kind == TunnelKind::Supersedes && t.label == "reschedule chain"));
}

#[test]
fn two_window_seed_commits_both_windows() {
    let (coordinator, handle) = open_estate();

    let records: Vec<String> = (1..=5)
        .map(|i| {
            format!(
                "{{\"id\": \"w{i}\", \"content\": \"window record {i}\", \
                 \"event_time\": \"2026-01-01T00:00:0{i}Z\", \"room\": \"rm\"}}"
            )
        })
        .collect();
    let json = format!(
        "{{\"format_version\": 1, \"name\": \"two-window\", \"records\": [{}]}}",
        records.join(",")
    );
    let path_guard = temp_seed_file(&json);
    let path = path_guard.path();

    let report = {
        let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
        bridge
            .import_seed_windowed(SeedImportRequest {
                seed_path: path,
                handle: &handle,
                default_wing: None,
                now: NOW,
                progress: None,
                mode: genius_locus_kit::EncodeSpeed::Foreground,
                window_size: 2,
            })
            .expect("import succeeds")
    };

    assert_eq!(report.drawers_written, 5);
    let frame = RecallFrame {
        filter_chain: vec![Filter::Unconfirmed],
        hydration_level: HydrationLevel::Structured,
        limit: Some(100),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coordinator.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    assert_eq!(drawers.len(), 5);
}

#[test]
fn zero_writes_on_collision() {
    let (coordinator, handle) = open_estate();

    let mut occupying = CaptureFrame::new(
        "occupies r0002",
        CaptureChannel::ImportedFile,
        "rm",
        LatticeAnchor::udc("000"),
        "test",
        "no-embedding",
    );
    occupying.lineage_id = Some(DrawerMapping::lineage_id("r0002"));
    coordinator
        .lock()
        .unwrap()
        .capture(&handle, occupying, NOW)
        .expect("capture");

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
        Ok(_) => panic!("expected lineage-collision error"),
        Err(VaultKitError::AdapterError(message)) => {
            assert!(message.contains("\"r0002\""), "got: {message}");
        }
        Err(other) => panic!("expected AdapterError; got {other:?}"),
    }

    // ZERO writes: only the pre-existing drawer, no facts, no stored
    // tunnels (synthetic containment tunnels excluded — see
    // stored_tunnels).
    let frame = RecallFrame {
        filter_chain: vec![Filter::Unconfirmed],
        hydration_level: HydrationLevel::Structured,
        limit: Some(100),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coordinator.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    assert_eq!(drawers.len(), 1);
    let facts = coordinator.lock().unwrap().recall_kg_facts(&handle).expect("facts");
    assert!(facts.is_empty());
    let tunnels = stored_tunnels(&coordinator, &handle, "Benchmark");
    assert!(tunnels.is_empty());
}

#[test]
fn zero_writes_on_invalid_file() {
    let (coordinator, handle) = open_estate();

    let path_guard = temp_seed_file(
        "{\"format_version\": 1, \"name\": \"bad\", \"records\": [\
          {\"id\": \"r1\", \"content\": \"c\", \"event_time\": \"2026-01-01T00:00:00Z\", \"room\": \"rm\"}],\
         \"tunnels\": [{\"from\": \"r1\", \"to\": \"r999\", \"kind\": \"references\"}]}",
    );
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
        Ok(_) => panic!("expected validation error"),
        Err(VaultKitError::SeedFileInvalid(message)) => {
            assert!(message.contains("\"r999\""), "got: {message}");
        }
        Err(other) => panic!("expected SeedFileInvalid; got {other:?}"),
    }

    let frame = RecallFrame {
        filter_chain: vec![Filter::Unconfirmed],
        hydration_level: HydrationLevel::Structured,
        limit: Some(100),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coordinator.lock().unwrap().recall(&handle, frame, NOW).expect("recall");
    assert!(drawers.is_empty());
}
