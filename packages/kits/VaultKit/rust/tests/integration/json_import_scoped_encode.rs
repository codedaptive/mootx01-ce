use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{
    coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode},
    estate_database_classifier::{classify, EstateDatabaseState},
    handle::EstateHandle,
    EncodeSpeed,
};
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::{inmemory::InMemoryStorage, storage::Storage};
use uuid::Uuid;
use vault_kit::json_import_bridge::{JsonImportBridge, JsonImportReport};

use crate::common;
use common::TempPath;

const NOW: i64 = 1_790_000_000_000;

fn provisioned_estate() -> (EstateCoordinator, EstateHandle) {
    let storage: Arc<InMemoryStorage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = match classify(storage.as_ref()) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    };
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).expect("store"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage as Arc<dyn Storage>,
            None,
            OwnerCredentials::new("json-import-scoped-encode"),
            EstateProvisionParams {
                estate_name: "Json Import Scoped Encode".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Ephemeral,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    (coord, handle)
}

/// A seed file of `count` records whose ids and bodies carry `tag`.
fn seed_file(tag: &str, count: usize) -> TempPath {
    let records: Vec<String> = (0..count)
        .map(|i| {
            format!(
                r#"{{"id":"{tag}-{i}","content":"{tag} record {i} about quince marmalade","event_time":"2026-01-0{}T09:00:00Z","room":"scoped-encode"}}"#,
                i + 1
            )
        })
        .collect();
    let path = TempPath::file(&format!("json-import-scoped-{tag}"), "json");
    std::fs::write(
        path.path(),
        format!(r#"{{"format_version":1,"name":"{tag}","records":[{}]}}"#, records.join(",")),
    )
    .expect("write seed");
    path
}

fn import(coord: &Arc<Mutex<EstateCoordinator>>, handle: &EstateHandle, path: &std::path::Path) -> JsonImportReport {
    JsonImportBridge::new(Arc::clone(coord))
        .import_seed(path, handle, None, NOW, None, EncodeSpeed::Foreground)
        .expect("import succeeds")
}

#[test]
fn each_import_call_enqueues_exactly_its_own_drawers() {
    let (coord, handle) = provisioned_estate();
    let coord = Arc::new(Mutex::new(coord));

    coord
        .lock()
        .unwrap()
        .capture_batch(
            &handle,
            ["foreign drawer one", "foreign drawer two"]
                .iter()
                .map(|body| {
                    CaptureFrame::new(
                        *body,
                        CaptureChannel::Typed,
                        "foreign",
                        LatticeAnchor::udc("000"),
                        "foreign-writer",
                        "test-model-v1",
                    )
                })
                .collect(),
            NOW,
        )
        .expect("row-only capture");
    let foreign_owed = coord.lock().unwrap().encode_unqueued_owed(&handle).expect("owed");
    assert!(foreign_owed >= 2, "the foreign drawers are owed an index; got {foreign_owed}");

    let seed_a = seed_file("alpha", 2);
    let first = import(&coord, &handle, seed_a.path());
    assert_eq!(first.drawers_written, 2);
    assert_eq!(first.enqueued_for_encode, 2, "call one queues its two drawers only");

    let seed_b = seed_file("beta", 3);
    let second = import(&coord, &handle, seed_b.path());
    assert_eq!(second.drawers_written, 3);
    assert_eq!(
        second.enqueued_for_encode, 3,
        "call two queues its three drawers only, not call one's or the foreign ones"
    );

    coord.lock().unwrap().await_encode_drain(&handle).expect("drain");
    let still_owed = coord.lock().unwrap().encode_unqueued_owed(&handle).expect("owed");
    assert!(still_owed >= 2, "the foreign drawers stay owed and visible; got {still_owed}");
    let statuses = coord.lock().unwrap().drain_statuses_at(&handle, NOW).expect("statuses");
    let encode = statuses
        .iter()
        .find(|s| s.name == genius_locus_kit::coordinator::DrainStatus::CORPUS_ENCODE_NAME)
        .expect("corpus_encode lane");
    assert!(encode.pending >= 2, "the lane reads the unqueued drawers as pending");

    let resumed = import(&coord, &handle, seed_b.path());
    assert_eq!(resumed.drawers_already_present, 3);
    assert_eq!(resumed.drawers_written, 0);
    assert_eq!(resumed.enqueued_for_encode, 0, "present and indexed drawers queue nothing");
}

/// A seed file of `count` records in `room`, ids and bodies carrying `tag`.
fn seed_in_room(tag: &str, room: &str, count: usize) -> TempPath {
    let records: Vec<String> = (0..count)
        .map(|i| format!(
            r#"{{"id":"{tag}-{i}","content":"{tag} record {i} about quince marmalade and copper kettles","event_time":"2026-01-01T09:00:00Z","room":"{room}"}}"#))
        .collect();
    let path = TempPath::file(&format!("json-import-rollup-{tag}"), "json");
    std::fs::write(path.path(), format!(r#"{{"format_version":1,"name":"{tag}","records":[{}]}}"#, records.join(","))).expect("write seed");
    path
}

/// Every node's (lookup name, depth, stored root, updated_at), walked from the estate root.
fn tree(coord: &EstateCoordinator, handle: &EstateHandle) -> std::collections::BTreeMap<Uuid, (String, i32, Option<String>, i64)> {
    let estate = coord.estate_for(handle).unwrap();
    let nodes = estate.node_store().expect("node store");
    let mut out = std::collections::BTreeMap::new();
    let mut pending = vec![nodes.root_node().unwrap().expect("root")];
    while let Some(node) = pending.pop() {
        out.insert(node.id, (node.lookup_name.clone(), node.depth, node.merkle_root.map(|r| format!("{r:?}")), node.updated_at));
        pending.extend(nodes.child_nodes(node.id).unwrap());
    }
    out
}

#[test]
fn import_calls_roll_up_only_their_rooms_and_match_the_full_recompute() {
    let (coord, handle) = provisioned_estate();
    let coord = Arc::new(Mutex::new(coord));
    coord
        .lock()
        .unwrap()
        .capture_batch(&handle, vec![CaptureFrame::new("a drawer no import touches", CaptureChannel::Typed,
            "untouched", LatticeAnchor::udc("000"), "other-writer", "test-model-v1")], NOW)
        .expect("capture");
    const BASELINE: i64 = NOW - 5_000;
    coord.lock().unwrap().estate_for(&handle).unwrap().recompute_all_merkle_roots(BASELINE).unwrap();

    const RECORDS_PER_ROOM: usize = 2;
    let seeds: Vec<_> = ["room-a", "room-b", "room-c"].iter().enumerate()
        .map(|(i, room)| seed_in_room(&format!("call{i}"), room, RECORDS_PER_ROOM)).collect();
    for seed in &seeds {
        let report = import(&coord, &handle, seed.path());
        assert_eq!(report.enqueued_for_encode, RECORDS_PER_ROOM);
    }
    coord.lock().unwrap().await_encode_drain(&handle).expect("drain");

    let after = tree(&coord.lock().unwrap(), &handle);
    let untouched = after.values().find(|(name, depth, _, _)| name == "untouched" && *depth == 2).expect("untouched room");
    assert_eq!(untouched.3, BASELINE, "no import call rolled up a room it did not touch");
    for room in ["room-a", "room-b", "room-c"] {
        assert!(after.values().any(|(name, _, root, _)| name == room && root.is_some()), "{room} carries a root");
    }
    coord.lock().unwrap().estate_for(&handle).unwrap().recompute_all_merkle_roots(NOW).unwrap();
    let recomputed = tree(&coord.lock().unwrap(), &handle);
    let roots = |t: &std::collections::BTreeMap<Uuid, (String, i32, Option<String>, i64)>|
        t.iter().map(|(id, v)| (*id, v.2.clone())).collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(roots(&after), roots(&recomputed), "the roots are the full recompute's");
}


