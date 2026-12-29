use std::time::{Duration, UNIX_EPOCH};

use locus_kit::adjectives::{AdjectiveSensitivity::Normal, State};
use persistence_kit::{predicate::StoragePredicate, storage::Storage, types::{Column, TypedValue}};
use substrate_types::RowVerb;

use super::topology_snapshot_support::{Fixture, NOW};

#[test]
fn topology_snapshot_state_only_tombstone() {
    let _guard = super::serial::shared();
    let mut f = Fixture::new();
    let drawer = f.capture("Wing", "Room", "drawer", Normal);
    f.coord.lock().unwrap().estate_for(&f.handle).unwrap()
        .rebin_room("Wing", "Room", (NOW * 1000) as i64).unwrap();
    let before = f.tick(0);
    let live_fingerprint = f.writes.lock().unwrap().last().unwrap().1.clone();
    let live = before["nodes"].as_array().unwrap().iter().find(|n| n["id"] == drawer.id).unwrap();
    assert!(live["communityId"].as_i64().unwrap() >= 0);
    assert_eq!(before["chestGroups"][0]["liveDrawerCount"], 1);
    let room_count = |snapshot: &serde_json::Value| snapshot["rooms"].as_array().unwrap().iter()
        .find(|r| r["id"] == live["roomId"]).unwrap()["liveDrawerCount"].clone();
    assert_eq!(room_count(&before), 1);

    f.store.mutate_state(&drawer.id, State::Tombstoned, RowVerb::Tombstone, "test", None, 2_524_608_000_000).unwrap();
    let stored = f.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(stored.state(), State::Tombstoned);
    assert_eq!(stored.tombstoned_at, None);
    let after = f.tick(2);
    let fingerprint = f.writes.lock().unwrap().last().unwrap().1.clone();
    assert_ne!(fingerprint, live_fingerprint);
    assert_eq!(fingerprint.split(':').nth(5), Some("1"), "dead-drawer count");
    let dead = after["nodes"].as_array().unwrap().iter().find(|n| n["id"] == drawer.id).unwrap();
    assert_eq!(dead["state"], "tombstoned");
    assert_eq!(dead["communityId"], -1);
    assert_eq!(dead["centrality"], 0.0);
    assert_eq!(dead["tombstonedTs"], "2050-01-01T00:00:00Z");
    assert_eq!(after["chestGroups"][0]["liveDrawerCount"], 0);
    assert_eq!(room_count(&after), 0);
}

#[test]
fn topology_snapshot_unstamped_instant_from_own_trail() {
    let _guard = super::serial::shared();
    let mut f = Fixture::new();
    let mut cases = vec![
        ("drawer A", f.capture("Wing", "Room", "drawer A", Normal), Some("tombstoned"), serde_json::json!("2050-01-01T00:00:00Z")),
        ("drawer B", f.capture("Wing", "Room", "drawer B", Normal), Some("tombstoned"), serde_json::json!("2051-01-01T00:00:00Z")),
    ];
    for name in ["live 1", "live 2", "live 3", "live 4", "live 5", "live 6"] {
        cases.push((name, f.capture("Wing", "Room", name, Normal), None, serde_json::Value::Null));
    }
    f.coord.lock().unwrap().estate_for(&f.handle).unwrap()
        .rebin_room("Wing", "Room", (NOW * 1000) as i64).unwrap();
    f.tick(0);
    f.store.mutate_state(&cases[0].1.id, State::Tombstoned, RowVerb::Tombstone, "test", None, 2_524_608_000_000).unwrap();
    for name in ["live 7", "live 8", "live 9"] {
        cases.push((name, f.capture("Wing", "Room", name, Normal), None, serde_json::Value::Null));
    }
    f.store.mutate_state(&cases[1].1.id, State::Tombstoned, RowVerb::Tombstone, "test", None, 2_556_144_000_000).unwrap();
    let snapshot = f.tick(2);
    for (name, drawer, state, tombstoned_ts) in cases {
        let node = snapshot["nodes"].as_array().unwrap().iter()
            .find(|node| node["id"] == drawer.id).unwrap_or_else(|| panic!("missing {name}"));
        if let Some(state) = state {
            assert_eq!(node["state"], state, "{name}");
        }
        assert_eq!(node.get("tombstonedTs"), Some(&tombstoned_ts), "{name}");
    }
    let fingerprint = f.writes.lock().unwrap().last().unwrap().1.clone();
    assert_eq!(fingerprint.split(':').nth(5), Some("2"), "dead-drawer count");
}

#[test]
fn topology_snapshot_unreadable_trail_writes_nothing() {
    let _guard = super::serial::shared();
    let mut f = Fixture::new();
    f.capture("Wing", "Room", "first", Normal);
    f.coord.lock().unwrap().estate_for(&f.handle).unwrap()
        .rebin_room("Wing", "Room", (NOW * 1000) as i64).unwrap();
    f.tick(0);
    let (count, fingerprint) = {
        let writes = f.writes.lock().unwrap();
        (writes.len(), writes.last().unwrap().1.clone())
    };

    let second = f.capture("Wing", "Room", "second", Normal);
    let rows = f.storage.row_store();
    let mut row = rows.query("drawers", None, &[], None, None).unwrap().remove(0).values;
    let TypedValue::Bitmap(bits) = row["adjectiveBitmap"] else { panic!("expected bitmap") };
    row.insert("id".into(), TypedValue::Text("not-a-uuid".into()));
    row.insert("adjectiveBitmap".into(), TypedValue::Bitmap((bits & !0x3F) | State::Tombstoned.raw_value()));
    row.insert("tombstonedAt".into(), TypedValue::Null);
    rows.insert("drawers", row).unwrap();
    assert!(f.coord.lock().unwrap().all_drawers(&f.handle).unwrap().iter().any(|d| d.id == "not-a-uuid"));

    f.governor.tick(UNIX_EPOCH + Duration::from_secs(NOW + 2));
    {
        let writes = f.writes.lock().unwrap();
        assert_eq!(writes.len(), count);
        assert_eq!(writes.last().unwrap().1, fingerprint);
    }

    let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text("not-a-uuid".into()));
    assert_eq!(rows.delete("drawers", &predicate).unwrap(), 1);
    let snapshot = f.tick(4);
    let writes = f.writes.lock().unwrap();
    assert_eq!(writes.len(), count + 1);
    assert_ne!(writes.last().unwrap().1, fingerprint);
    assert!(snapshot["nodes"].as_array().unwrap().iter().any(|node| node["id"] == second.id));
}
