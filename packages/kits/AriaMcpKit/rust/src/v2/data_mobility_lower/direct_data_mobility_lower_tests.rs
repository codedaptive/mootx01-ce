// codechi:test rit
use std::collections::BTreeMap;

use uuid::Uuid;

use crate::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use crate::test_scratch::ScratchDir;
use crate::v2::data_mobility::{
    V2DatasetQueryRequest, V2DatasetStatsRequest, V2FdcReclassifyMode, V2FileDatasetRequest, V2ImportMode,
    V2JsonImportLowerError, V2JsonImportRequest, V2PalaceImportRequest, V2ReclassifyFdcRequest, V2ReindexRequest,
    V2ReindexState, V2VaultStatusRequest,
};
use crate::v2::data_mobility::V2DataMobilityLower;

use super::reindex_kit_lanes::reindex_kit_lanes;
use super::test_support::admission;
use super::DirectDataMobilityLower;

#[test]
fn reclassify_uses_the_direct_fixed_dry_run_seam() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let report =
        lower.reclassify_fdc(
            &admission(&registry),
            &V2ReclassifyFdcRequest {
                estate_id: None,
                apply: false,
                mode: V2FdcReclassifyMode::SuspectOnly,
                limit: None,
                selections: Vec::new(),
            },
        ).expect("empty estate has a valid typed dry-run report");
    assert!(!report.applied);
    assert_eq!(report.mode, "suspectOnly");
    assert_eq!(report.scanned, 0);
    assert_eq!(report.updated, 0);
}

#[test]
fn reindex_lanes_drop_wing_lsa_while_it_is_disabled() {
    assert_eq!(reindex_kit_lanes("all", false), vec!["lexicon".to_string()]);
    assert!(reindex_kit_lanes("dense", false).is_empty());
    assert_eq!(reindex_kit_lanes("all", true), vec!["lsa".to_string(), "lexicon".to_string()]);
    assert_eq!(reindex_kit_lanes("dense", true), vec!["lsa".to_string()]);
}

/// With wing LSA switched off the reindex builds no wing LSA in either lane
/// and its receipt says the lane is disabled.
#[test]
fn reindex_reports_the_wing_lsa_lane_disabled_and_builds_none() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    for lanes in ["all", "dense"] {
        let mut request = V2ReindexRequest::default();
        request.lanes = lanes.into();
        let V2ReindexState::Rebuilt(report) = lower.reindex(&admission(&registry), &request).unwrap()
            else { panic!("expected scoped rebuild receipt") };
        assert!(report.completed, "{lanes}");
        assert_eq!(report.rebuilt_wing_count, 0, "{lanes}: no wing LSA is built");
        assert!(report.owed_signals.iter().all(|owed| owed.lane != "lsa"), "{lanes}: no lsa signal is owed");
        assert_eq!(report.lsa_lane.as_deref(), Some("disabled"), "{lanes}");
    }
}

#[test]
fn reindex_starts_through_the_direct_selected_estate_seam() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let result = lower.reindex(&admission(&registry), &V2ReindexRequest::default()).unwrap();
    let V2ReindexState::Rebuilt(report) = result else { panic!("expected scoped rebuild receipt") };
    assert!(report.completed);
    assert!(report.touched_wings.is_empty());
    assert_eq!(report.rebuilt_wing_count, 0);
}

/// An estate-wide reindex completes with no drawers left for the
/// encode-missing sweep to queue.
#[test]
fn estate_reindex_leaves_no_drawer_unqueued() {
    use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
    let registry = EstateRegistry::new_inmemory_with(crate::estate_registry::EstateOpening::TRANSIENT);
    let open = &registry.default;
    for index in 0..3 {
        let mut frame = CaptureFrame::new(&format!("resume note {index} about the harbour ferry"),
            CaptureChannel::Typed, "notes", LatticeAnchor::udc("100"), "reindex-resume-test", "default");
        frame.wing = Some("resume".into());
        open.coord.lock().unwrap().capture(&open.handle, frame, 1_790_000_000_000).unwrap();
    }
    let missing = || open.coord.lock().unwrap().sweep_reindex_missing(&open.handle, None, 1_790_000_000_000).unwrap()
        .map_or(0, |(_, jobs, _, _)| jobs.len());
    let lower = DirectDataMobilityLower::new(&registry);
    let mut estate_scope = V2ReindexRequest::default();
    estate_scope.scope = "estate".into();
    let before = missing();
    let result = lower.reindex(&admission(&registry), &estate_scope).unwrap();
    let V2ReindexState::Rebuilt(report) = result else { panic!("expected scoped rebuild receipt") };
    assert!(report.completed, "owed: {:?}", report.owed_signals);
    assert_eq!(missing(), 0, "nothing is left unqueued once the reindex returns (was {before} before)");
}

#[test]
fn dataset_file_query_and_stats_use_direct_typed_seams() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let admitted = admission(&registry);
    let filed = lower.file_dataset(
        &admitted,
        &V2FileDatasetRequest {
            name: "fruit-scores".to_owned(),
            location: "lab/produce".to_owned(),
            columns: Some(vec![
                JsonValue::try_from(serde_json::json!({"name":"label","type":"text"})).unwrap(),
                JsonValue::try_from(serde_json::json!({"name":"score","type":"int"})).unwrap(),
            ]),
            rows: Some(vec![
                JsonValue::try_from(serde_json::json!({"label":"apple","score":95})).unwrap(),
                JsonValue::try_from(serde_json::json!({"label":"banana","score":80})).unwrap(),
            ]),
            csv_path: None,
            wing: None,
            sensitivity: None,
            estate_id: None,
        },
    ).expect("typed file_dataset");
    assert_eq!(filed.columns, 2);
    assert_eq!(filed.rows, 2);

    let query = lower.dataset_query(
        &admitted,
        &V2DatasetQueryRequest {
            dataset_id: filed.dataset_id,
            where_clause: Some(BTreeMap::from([
                ("col".to_owned(), JsonValue::String("score".to_owned())),
                ("op".to_owned(), JsonValue::String("gte".to_owned())),
                ("val".to_owned(), JsonValue::Integer(90)),
            ])),
            order_by: None,
            limit: Some(1000),
            columns: Some(vec![JsonValue::String("label".to_owned())]),
            estate_id: None,
        },
    ).expect("typed dataset_query");
    assert_eq!(query.rows_returned, 1);
    assert_eq!(query.rows[0].get("label"), Some(&JsonValue::String("apple".to_owned())));

    let stats = lower.dataset_stats(
        &admitted,
        &V2DatasetStatsRequest {
            dataset_id: filed.dataset_id,
            column: Some("score".to_owned()),
            estate_id: None,
        },
    ).expect("typed dataset_stats");
    assert_eq!(stats.stats["score"].count, 2);
}

#[test]
fn selected_dataset_filing_refuses_quiesced_handle_before_creating_a_handle() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let admitted = admission(&registry);
    {
        let mut coordinator = registry.default.coord.lock().unwrap();
        coordinator
            .quiesce(&registry.default.handle)
            .expect("quiesce selected estate");
    }

    let filing = lower.file_dataset(
        &admitted,
        &V2FileDatasetRequest {
            name: "must-not-file".to_owned(),
            location: "lab/blocked".to_owned(),
            columns: Some(vec![JsonValue::try_from(serde_json::json!({"name":"label","type":"text"})).unwrap()]),
            rows: Some(vec![JsonValue::try_from(serde_json::json!({"label":"blocked"})).unwrap()]),
            csv_path: None,
            wing: None,
            sensitivity: None,
            estate_id: None,
        },
    );
    assert!(filing.is_err(), "typed filing must reject before DDL/handle capture");
    let coordinator = registry.default.coord.lock().unwrap();
    let estate = coordinator
        .estate_for(&registry.default.handle)
        .expect("quiesced estate remains readable for regression inspection");
    assert!(estate.all_drawers().expect("drawer inventory").is_empty(),
        "quiesced selected filing must not create a dataset handle");
}

#[test]
fn direct_imports_preserve_source_missing_path_behavior() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let scratch = ScratchDir::new("aria-v2-missing");
    let missing = scratch.join("missing");
    let palace = lower.palace_import(
        &admission(&registry),
        &V2PalaceImportRequest {
            palace_path: missing.display().to_string(),
            mode: Some(V2ImportMode::Foreground),
            topics: "cycle".into(),
            estate_id: None,
        },
    ).expect("PalaceBridge treats a missing root as an empty import");
    assert_eq!(palace.drawers_written, 0);
    assert_eq!(palace.enqueued_for_encode, 0);
    assert!(matches!(
        lower.json_import(
            &admission(&registry),
            &V2JsonImportRequest {
                path: missing.display().to_string(),
                estate_id: None,
                return_id_map: false, topics: "cycle".into(),
            },
        ),
        // A path that does not resolve is the availability class, never
        // the seed-decode class (no oracle on paths).
        Err(V2JsonImportLowerError::Unavailable(_)),
    ));
}

#[test]
fn json_import_malformed_source_then_corrected_retry_writes_once() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let scratch = ScratchDir::new("aria-v2-json-retry");
    std::fs::create_dir_all(scratch.path()).expect("scratch root");
    let path = scratch.join("seed.json");
    std::fs::write(&path, "{not-json").expect("write malformed seed");
    let request = V2JsonImportRequest { path: path.display().to_string(), estate_id: None, return_id_map: false, topics: "cycle".into() };
    assert!(
        matches!(lower.json_import(&admission(&registry), &request), Err(V2JsonImportLowerError::InvalidSeed(_))),
        "a malformed seed is the file-decode class"
    );
    std::fs::write(&path, r#"{"format_version":1,"name":"retry","records":[{"id":"once","content":"corrected retry","event_time":"2026-09-09T00:00:00Z","room":"handoff/room","exportability":"public"}]}"#)
        .expect("write corrected seed");
    let report = lower.json_import(&admission(&registry), &request);
    let report = report.expect("corrected retry imports");
    assert_eq!(report.drawers_written, 1);
    let id_map = report.id_map.expect("direct import retains record-to-drawer receipt");
    assert_eq!(id_map.len(), 1);
    assert!(id_map.contains_key("once"));
}

#[test]
fn vault_status_projects_the_direct_manifest_snapshot() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let scratch = ScratchDir::new("aria-v2-missing");
    let path = scratch.join("vault");
    let result = lower.vault_status(
        &admission(&registry),
        &V2VaultStatusRequest { vault_path: path.display().to_string() },
    ).expect("missing manifest is a typed status, not a refusal");
    assert!(!result.manifest_present);
    assert_eq!(result.note_count, None);
    assert_eq!(result.last_export, None);
}

#[test]
fn selected_estate_must_match_admission() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = DirectDataMobilityLower::new(&registry);
    let mut rejected = admission(&registry);
    rejected.estate_id = Uuid::new_v4();
    assert!(matches!(lower.selected_open(&rejected), Err(_)));
}
