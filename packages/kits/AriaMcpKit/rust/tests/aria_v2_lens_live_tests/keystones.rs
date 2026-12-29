// codechi:test rit
use std::collections::BTreeMap;

use crate::test_support;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use test_support::SelectedV2Session;
use aria_mcp::v2::lens_lower::{CoordinatorRecallLensLower, project_data};
use aria_mcp::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensLower, V2RecallLensOperation, V2RecallLensRequest};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelLifecycle;
use persistence_kit::{Column, StoragePredicate};
use persistence_kit::types::TypedValue;
use std::sync::Arc;

use super::support::file;

fn keystone_fixture() -> (SelectedV2Session, String, String, String) {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let hub = file(&session, "keystone hub");
    let marked = file(&session, "keystone marked leaf");
    let other = file(&session, "keystone other leaf");
    for (id, target) in [("10000000-0000-4000-8000-000000000000", &marked), ("20000000-0000-4000-8000-000000000000", &other)] {
        let mut tunnel = Tunnel::new(id.to_owned(), "lens-live-room".to_owned(), "hub".to_owned(), "lens-live-room".to_owned(), "leaf".to_owned(), "references".to_owned(), "test".to_owned(), 1_791_220_950_000).with_lifecycle(TunnelLifecycle::Active);
        tunnel.source_drawer_id = Some(hub.clone());
        tunnel.target_drawer_id = Some(target.clone());
        session.default.store.add_tunnel(&tunnel).unwrap();
    }
    let drawer = session.default.store.get_drawer(&marked).unwrap().unwrap();
    let storage = session.coord.lock().unwrap().migration_storage(&session.default.handle).unwrap();
    storage.row_store().update("drawers", BTreeMap::from([
        ("operationalBitmap".to_owned(), TypedValue::Bitmap(drawer.operational_bitmap | DrawerFeatureFlags::IS_KEYSTONE)),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(marked.clone()))).unwrap();
    (session, hub, marked, other)
}

#[test]
fn unit2_keystone_only_filters_after_top_k() {
    let (session, hub, marked, other) = keystone_fixture();
    let call = |extra: BTreeMap<String, JsonValue>| {
        let mut arguments = args!["wing" => "lens-live-room", "topK" => "3"];
        arguments.extend(extra);
        session.call("moot_lens_keystones", &arguments).unwrap()["structuredContent"]["data"]["keystones"].clone()
    };
    let all = call(args![]);
    let rows = all.as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["id"], hub);
    assert!(rows.iter().any(|row| row["id"] == marked));
    assert!(rows.iter().any(|row| row["id"] == other));
    assert_eq!(call(args!["keystoneOnly" => "false"]), all);
    let filtered = call(args!["keystoneOnly" => "true"]);
    assert_eq!(filtered.as_array().unwrap().len(), 1);
    assert_eq!(filtered[0]["id"], marked);
    let top_one = session.call("moot_lens_keystones", &args!["wing" => "lens-live-room", "topK" => "1", "keystoneOnly" => "true"]).unwrap();
    assert_eq!(top_one["structuredContent"]["data"]["keystones"], serde_json::json!([]));
}

#[test]
fn unit2_keystones_ceiling_drops_hidden_drawer_entirely() {
    let (session, hub, marked, other) = keystone_fixture();
    let drawer = session.default.store.get_drawer(&marked).unwrap().unwrap();
    let storage = session.coord.lock().unwrap().migration_storage(&session.default.handle).unwrap();
    storage.row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".to_owned(), TypedValue::Bitmap((drawer.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6))),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(marked.clone()))).unwrap();
    let admission = V2RecallLensAdmission {
        estate_id: session.default.estate_id,
        estate_handle: session.default.handle.clone(),
        caller_binding: "test".to_owned(), authorization_generation: "test".to_owned(),
        authorization_frame: RecallFrame::new(vec![Filter::SensitivityAtMost(AdjectiveSensitivity::Elevated)]),
        now_millis: 1_791_220_960_000,
    };
    let request = V2RecallLensRequest::decode(V2RecallLensOperation::LensKeystones, &JsonValue::try_from(serde_json::json!({"wing":"lens-live-room", "topK":"3"})).unwrap()).unwrap();
    let lower = CoordinatorRecallLensLower::new(Arc::clone(&session.coord), vec![])
        .with_maximum_sensitivity(Some(AdjectiveSensitivity::Elevated));
    let data = project_data(&lower.execute(&admission, &request).unwrap()).unwrap();
    let rows = data["keystones"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "above-ceiling rows must not appear, even sparsely: {rows:?}");
    assert!(rows.iter().any(|row| row["id"] == hub));
    assert!(rows.iter().any(|row| row["id"] == other));
    assert!(!rows.iter().any(|row| row["id"] == marked));
}
