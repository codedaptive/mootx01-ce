use super::support::*;

// --- chests (ADR-026, spec § 12) ---


#[test]
fn identical_content_does_not_collapse_chests() {
    let estate = make_estate();
    // One full range plus one overflow row proves that equal keys still name two chests.
    let frames: Vec<CaptureFrame> = (0..chest_placement::FILL + 1).map(|_| chest_frame("the same note every time", "study")).collect();
    estate.capture_batch(frames, 1_700_000_001_000).unwrap();
    let audit_before = audit_count(&estate);
    assert_eq!(estate.rebin_room("w", "study", 1_700_000_100_000).unwrap(), 2);
    let chests = estate.chests_in("w", "study").unwrap();
    assert_eq!(chests.iter().map(|c| c.count).collect::<Vec<_>>(), vec![chest_placement::FILL, 1], "two ranges at one key are two chests, not one oversized chest");
    assert_ne!(chests[0].chest_node_id, chests[1].chest_node_id);
    assert_eq!(chests[0].low_key, chests[1].low_key, "both chests carry the same low key");
    let ns = estate.node_store().unwrap().clone();
    let room_id = ns.get_node(Uuid::parse_str(&chests[0].chest_node_id).unwrap()).unwrap().unwrap().parent_id.unwrap();
    let hex = chests[0].low_key.hex();
    use crate::node_store::NodeStore;
    assert_eq!(chests[0].chest_node_id, NodeStore::chest_id(room_id, &NodeStore::chest_name(&hex, false, 0)).to_string().to_uppercase());
    assert_eq!(chests[1].chest_node_id, NodeStore::chest_id(room_id, &NodeStore::chest_name(&hex, false, 1)).to_string().to_uppercase(),
        "the second range at a key is named by ordinal and gets its own derived id");
    assert_eq!(audit_count(&estate), audit_before + 1);
    // A new capture at the same key joins the newest range at that key.
    let more = estate.capture(chest_frame("the same note every time", "study"), 1_700_000_200_000).unwrap();
    assert_eq!(crate::id_binding::id_key(&more.parent_node_id), chests[1].chest_node_id);
}

#[test]
fn hidden_drawers_deal_apart() {
    use crate::adjectives::AdjectiveSensitivity;
    use crate::node_store::NodeStore;
    // Three visible chests and two hidden chests need only one overflow row per class.
    let visible_count = 2 * chest_placement::FILL + 1;
    let hidden_count = chest_placement::FILL + 1;
    // Visible-only estate: the reference deal.
    let reference = make_estate();
    let visible: Vec<CaptureFrame> = (0..visible_count).map(|i| chest_frame(&format!("note {i} on topic {}", i % 7), "study")).collect();
    reference.capture_batch(visible.clone(), 1_700_000_001_000).unwrap();
    reference.rebin_room("w", "study", 1_700_000_100_000).unwrap();
    let reference_chests = reference.chests_in("w", "study").unwrap();
    let rns = reference.node_store().unwrap().clone();
    let reference_parents: BTreeMap<String, String> = reference.store.drawers_in_wing_room("w", "study").unwrap()
        .into_iter().map(|d| (d.content, d.parent_node_id)).collect();

    // The same visible drawers plus hidden ones interleaved by key.
    let estate = make_estate();
    let mut frames = visible;
    for i in 0..hidden_count {
        let mut f = chest_frame(&format!("hidden note {i} on topic {}", i % 5), "study");
        f.sensitivity = if i % 2 == 0 { AdjectiveSensitivity::Restricted } else { AdjectiveSensitivity::Secret };
        frames.push(f);
    }
    estate.capture_batch(frames, 1_700_000_001_000).unwrap();
    assert_eq!(estate.rebin_room("w", "study", 1_700_000_100_000).unwrap(), 5);
    let chests = estate.chests_in("w", "study").unwrap();
    let ns = estate.node_store().unwrap().clone();
    let room_id = ns.get_node(Uuid::parse_str(&chests[0].chest_node_id).unwrap()).unwrap().unwrap().parent_id.unwrap();
    let hidden_chests: HashSet<String> = chests.iter()
        .filter(|c| NodeStore::chest_is_hidden(&ns.get_node(Uuid::parse_str(&c.chest_node_id).unwrap()).unwrap().unwrap().display_name))
        .map(|c| c.chest_node_id.clone())
        .collect();
    assert_eq!(hidden_chests.len(), 2, "one full hidden range and its overflow deal into two hidden chests");
    let visible_names: HashSet<String> = chests.iter().filter(|c| !hidden_chests.contains(&c.chest_node_id)).map(|c| c.low_key.hex()).collect();
    assert_eq!(visible_names, reference_chests.iter().map(|c| c.low_key.hex()).collect::<HashSet<_>>(),
        "hidden drawers moved no visible boundary");
    for d in estate.store.drawers_in_wing_room("w", "study").unwrap() {
        let node = ns.get_node(Uuid::parse_str(&d.parent_node_id).unwrap()).unwrap().unwrap();
        let hidden = matches!(d.adjective_sensitivity(), AdjectiveSensitivity::Restricted | AdjectiveSensitivity::Secret);
        assert_eq!(NodeStore::chest_is_hidden(&node.display_name), hidden, "a drawer sits in a chest of its own class");
        if !hidden {
            let reference_node = rns.get_node(Uuid::parse_str(&reference_parents[&d.content]).unwrap()).unwrap().unwrap();
            assert_eq!(node.display_name, reference_node.display_name, "same visible chest as without any hidden drawer");
        }
    }
    // Placement of new captures follows the class.
    let mut secret = chest_frame("a brand new secret", "study");
    secret.sensitivity = AdjectiveSensitivity::Secret;
    let placed_secret = estate.capture(secret, 1_700_000_200_000).unwrap();
    assert!(hidden_chests.contains(&crate::id_binding::id_key(&placed_secret.parent_node_id)));
    let placed_visible = estate.capture(chest_frame("a brand new visible note", "study"), 1_700_000_200_001).unwrap();
    let visible_parent = crate::id_binding::id_key(&placed_visible.parent_node_id);
    assert!(!hidden_chests.contains(&visible_parent) && visible_parent != room_id.to_string().to_uppercase());
    assert!(chests.iter().any(|c| c.chest_node_id == visible_parent));
}

fn chest_frame(content: &str, room: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("5"), "bilby", "test-v1");
    f.wing = Some("w".to_string());
    f
}

fn key_hex(content: &str) -> String {
    chest_placement::key(&content_fingerprint::fingerprint(content)).hex()
}

/// Spec § 12 placement rule over a chest list, computed independently of
/// `NodeStore::placement_parent`.
fn expected_chest(content: &str, chests: &[ChestRange]) -> String {
    let hex = key_hex(content);
    chests
        .iter()
        .filter(|c| c.low_key.hex() <= hex)
        .last()
        .unwrap_or(&chests[0])
        .chest_node_id
        .clone()
}

fn audit_count(estate: &Estate) -> usize {
    estate.store.storage().unwrap().audit_log().count().unwrap()
}

#[test]
fn chest_rebin_deals_sorted_keys_into_derived_chests() {
    let estate = make_estate();
    // Two full ranges plus one overflow row exercise all three chests and the partial tail.
    let drawer_count = 2 * chest_placement::FILL + 1;
    let frames: Vec<CaptureFrame> = (0..drawer_count).map(|i| chest_frame(&format!("note {i} on topic {}", i % 7), "study")).collect();
    let drawers = estate.capture_batch(frames, 1_700_000_001_000).unwrap();
    let ns = estate.node_store().unwrap().clone();
    let room_id = Uuid::parse_str(&drawers[0].parent_node_id).unwrap();
    assert_eq!(ns.get_node(room_id).unwrap().unwrap().depth, 2, "before a re-bin a drawer sits on the room");
    let root_before = estate.compute_room_merkle_root(room_id).unwrap();
    let audit_before = audit_count(&estate);

    assert_eq!(estate.rebin_room("w", "study", 1_700_000_100_000).unwrap(), 3);
    let chests = estate.chests_in("w", "study").unwrap();
    assert_eq!(chests.iter().map(|c| c.count).collect::<Vec<_>>(), vec![chest_placement::FILL, chest_placement::FILL, 1]);
    let mut lows: Vec<MortonKey> = chests.iter().map(|c| c.low_key).collect();
    lows.sort();
    assert_eq!(lows, chests.iter().map(|c| c.low_key).collect::<Vec<_>>(), "chests come back in key order");
    for chest in &chests {
        assert_eq!(chest.chest_node_id, crate::node_store::NodeStore::chest_id(room_id, &chest.low_key.hex()).to_string().to_uppercase());
        assert_eq!(ns.get_node(Uuid::parse_str(&chest.chest_node_id).unwrap()).unwrap().unwrap().depth, 3);
    }
    assert_eq!(audit_count(&estate), audit_before + 1, "one event per re-bin");

    let after = estate.store.drawers_in_wing_room("w", "study").unwrap();
    let ids_after: HashSet<String> = after.iter().map(|d| d.id.clone()).collect();
    assert_eq!(ids_after, drawers.iter().map(|d| d.id.clone()).collect::<HashSet<_>>());
    let chest_ids: HashSet<String> = chests.iter().map(|c| c.chest_node_id.clone()).collect();
    for d in &after {
        assert!(chest_ids.contains(&crate::id_binding::id_key(&d.parent_node_id)));
        assert_eq!(crate::id_binding::id_key(&d.parent_node_id), expected_chest(&d.content, &chests));
    }
    // ADR-027 D1: each chest carries its own root and the room folds
    // them. The re-bin itself stores every chest's root and rolls the
    // room up over them (no recompute pass in between), so a later
    // incremental rollup folds current sibling roots; the full recompute
    // must then agree with what the re-bin stored.
    let mut stored_roots = Vec::new();
    for chest in &chests {
        let node = ns.get_node(Uuid::parse_str(&chest.chest_node_id).unwrap()).unwrap().unwrap();
        assert!(node.merkle_root.is_some(), "the re-bin stores a root on every chest it deals");
        assert_eq!(node.merkle_root.unwrap(), estate.compute_chest_merkle_root(node.id).unwrap());
        stored_roots.push(node.merkle_root);
    }
    let room_root = estate.compute_room_merkle_root(room_id).unwrap();
    assert_ne!(room_root, root_before, "the room root folds its chests' roots");
    assert_eq!(ns.get_node(room_id).unwrap().unwrap().merkle_root.unwrap(), room_root, "the re-bin rolled the room up");
    estate.recompute_all_merkle_roots(1_700_000_101).unwrap();
    let recomputed: Vec<_> = chests.iter()
        .map(|c| ns.get_node(Uuid::parse_str(&c.chest_node_id).unwrap()).unwrap().unwrap().merkle_root)
        .collect();
    assert_eq!(recomputed, stored_roots, "the full recompute agrees with the roots the re-bin stored");
    assert_eq!(ns.get_node(room_id).unwrap().unwrap().merkle_root.unwrap(), room_root);
    // Every room-set read and count covers the chests.
    assert_eq!(estate.store.drawers_in_wing("w").unwrap().len(), drawer_count);
    assert_eq!(estate.store.list_wings().unwrap().iter().map(|w| w.drawer_count).collect::<Vec<_>>(), vec![i64::try_from(drawer_count).unwrap()]);
    assert_eq!(estate.store.list_rooms(Some("w")).unwrap().iter().map(|r| r.drawer_count).collect::<Vec<_>>(), vec![i64::try_from(drawer_count).unwrap()]);

    let parents_before: BTreeMap<String, String> = after.iter().map(|d| (d.id.clone(), d.parent_node_id.clone())).collect();
    assert_eq!(estate.rebin_room("w", "study", 1_700_000_200_000).unwrap(), 3);
    assert_eq!(estate.chests_in("w", "study").unwrap(), chests);
    for d in estate.store.drawers_in_wing_room("w", "study").unwrap() {
        assert_eq!(parents_before[&d.id], d.parent_node_id);
    }
    assert_eq!(audit_count(&estate), audit_before + 2);
}

#[test]
fn chest_capture_and_reanchor_place_by_key_and_withdraw_rolls_up() {
    let estate = make_estate();
    let frames: Vec<CaptureFrame> = (0..300).map(|i| chest_frame(&format!("entry {i} about {}", i % 5), "study")).collect();
    estate.capture_batch(frames, 1_700_000_001_000).unwrap();
    estate.rebin_room("w", "study", 1_700_000_100_000).unwrap();
    let chests = estate.chests_in("w", "study").unwrap();
    assert_eq!(chests.len(), 2);
    let ns = estate.node_store().unwrap().clone();

    let fresh = estate.capture(chest_frame("a fresh note about gardening", "study"), 1_700_000_101_000).unwrap();
    assert_eq!(crate::id_binding::id_key(&fresh.parent_node_id), expected_chest(&fresh.content, &chests));

    let elsewhere = estate.capture(chest_frame("moved from the kitchen", "kitchen"), 1_700_000_102_000).unwrap();
    assert_eq!(ns.get_node(Uuid::parse_str(&elsewhere.parent_node_id).unwrap()).unwrap().unwrap().depth, 2);
    estate.reanchor_at(&elsewhere.id, Some("study"), None, None, 1_700_000_102_500).unwrap();
    let moved = estate.store.get_drawer(&elsewhere.id).unwrap().unwrap();
    assert_eq!(crate::id_binding::id_key(&moved.parent_node_id), expected_chest(&moved.content, &chests));
    assert_eq!(estate.store.drawers_in_wing_room("w", "study").unwrap().len(), 302);
    assert!(estate.store.drawers_in_wing_room("w", "kitchen").unwrap().is_empty());

    estate.withdraw(&fresh.id, None, 1_700_000_103_000).unwrap();
    let room = ns.room_node_for_parent(Uuid::parse_str(&fresh.parent_node_id).unwrap()).unwrap().unwrap();
    assert!(ns.get_node(room.id).unwrap().unwrap().merkle_root.is_some(), "withdraw rolled the room up through its chest");
}

#[test]
fn chest_empty_room_rebin_retires_chests_and_revives_them_by_id() {
    let estate = make_estate();
    let frames: Vec<CaptureFrame> = (0..3).map(|i| chest_frame(&format!("short {i}"), "study")).collect();
    let drawers = estate.capture_batch(frames, 1_700_000_001_000).unwrap();
    estate.rebin_room("w", "study", 1_700_000_100_000).unwrap();
    let chests = estate.chests_in("w", "study").unwrap();
    assert_eq!(chests.len(), 1);
    for d in &drawers {
        estate.reanchor_at(&d.id, Some("attic"), None, None, 1_700_000_150_000).unwrap();
    }
    assert_eq!(estate.rebin_room("w", "study", 1_700_000_200_000).unwrap(), 0);
    assert!(estate.chests_in("w", "study").unwrap().is_empty());
    let ns = estate.node_store().unwrap().clone();
    let retired = ns.get_node(Uuid::parse_str(&chests[0].chest_node_id).unwrap()).unwrap().unwrap();
    assert!(retired.is_tombstoned());
    let back = estate.capture(chest_frame("short again", "study"), 1_700_000_201_000).unwrap();
    let room_id = Uuid::parse_str(&back.parent_node_id).unwrap();
    assert_eq!(ns.get_node(room_id).unwrap().unwrap().depth, 2);
    assert_eq!(estate.containers_in("w", "study").unwrap()[0].chest_node_id, room_id.to_string().to_uppercase(), "containers_in reports the room id upper-case");
    assert_eq!(estate.rebin_room("w", "study", 1_700_000_300_000).unwrap(), 1);
    let revived = estate.chests_in("w", "study").unwrap();
    assert_eq!(revived[0].chest_node_id, crate::node_store::NodeStore::chest_id(room_id, &revived[0].low_key.hex()).to_string().to_uppercase());
    assert!(ns.get_node(Uuid::parse_str(&revived[0].chest_node_id).unwrap()).unwrap().unwrap().is_active());
    assert!(estate.chests_in("w", "no-such-room").unwrap().is_empty());
    assert!(estate.rebin_room("w", "no-such-room", 1_700_000_400_000).is_err());
}
