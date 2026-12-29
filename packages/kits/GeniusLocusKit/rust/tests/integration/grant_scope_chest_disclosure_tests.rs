use std::collections::{BTreeMap, BTreeSet};

use super::node_tree_support::{capture, current, open, open_requester, rebin, NOW, NOW_F64};
use genius_locus_kit::{CustodyMode, GrantLifetime, GrantOptions, GrantScope, ReSharePermission};
use locus_kit::{adjectives::AdjectiveSensitivity::Normal, filter::{Filter, RecallFrame}};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use uuid::Uuid;

fn disclosed(scope: GrantScope) -> (BTreeSet<String>, BTreeSet<String>, String) {
    let (mut coordinator, source) = open();
    let requester = open_requester(&mut coordinator);
    let chest_drawer = capture(&coordinator, &source, "W", "R", "first source memory", Normal);
    let room_id = chest_drawer.parent_node_id.clone();
    rebin(&coordinator, &source, "W", "R");
    assert_ne!(current(&coordinator, &source, &chest_drawer).parent_node_id, room_id);
    let direct = capture(&coordinator, &source, "W", "R", "direct source memory", Normal);
    coordinator.inventory_snapshot_storage(&source).unwrap().row_store().update(
        "drawers",
        BTreeMap::from([("parent_node_id".into(), TypedValue::Text(room_id))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(direct.id.clone())),
    ).unwrap();
    let same_room = capture(&coordinator, &source, "W2", "R", "same room other wing", Normal);
    let wing_named_room = capture(&coordinator, &source, "W2", "W", "room named as wing", Normal);
    rebin(&coordinator, &source, "W2", "W");
    let grant = coordinator.issue_grant(&source, GrantOptions {
        grantee_estate_id: Uuid::from_bytes(requester.estate_uuid), scope,
        custody_mode: CustodyMode::HandedOver, lifetime: GrantLifetime::Permanent,
        content_level: 0, re_share_permission: ReSharePermission::None,
    }, NOW_F64).unwrap().grant;
    coordinator.grant_store_mut(&source).unwrap().set_budget(grant.id, 1.0).unwrap();
    let actual = coordinator.federated_recall(RecallFrame::new(vec![Filter::Unconfirmed]), &source, &requester, NOW_F64 + 1.0, NOW + 1)
        .unwrap().drawers.into_iter().map(|drawer| drawer.id).collect();
    assert_ne!(same_room.id, wing_named_room.id);
    (actual, BTreeSet::from([chest_drawer.id, direct.id]), same_room.id)
}

#[test]
fn wing_grant_discloses_only_that_wing() {
    let (actual, expected, _) = disclosed(GrantScope::Wing("W".into()));
    assert_eq!(actual, expected);
}

#[test]
fn room_grant_discloses_same_named_room_in_other_wing() {
    let (actual, mut expected, same_room) = disclosed(GrantScope::Room("R".into()));
    expected.insert(same_room);
    assert_eq!(actual, expected);
}
