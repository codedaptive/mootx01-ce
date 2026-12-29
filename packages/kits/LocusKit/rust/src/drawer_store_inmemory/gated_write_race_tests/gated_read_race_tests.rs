// codechi:test rit
//! Gated writes read their row inside the write transaction: vault-class mark, accept, withdrawal and room-move races;
//! and `Drawer::adjective_sensitivity_read_up` reading off-tier raws up (not a race).
use super::*;

/// The caller reads the drawer's operational bitmap (no vault-class mark)
/// and writes it back. A peer's write that marks the drawer vault-class
/// (bit 30) commits as the gated write opens its transaction. The mark is
/// grow-only, so the write must keep it; a gate that read the row before
/// its transaction would clear it.
#[test]
fn a_write_racing_the_gated_read_cannot_clear_the_vault_class_mark() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let racing = Arc::new(RacingStorage { inner: inner.clone(), race: Mutex::new(None) });
    let store = InMemoryDrawerStore::with_dyn_storage(racing.clone(), NOW, None).unwrap();
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(&id, "racing content", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    store.add_drawer(&drawer, NOW).unwrap();
    let seen = stored_operational(inner.as_ref(), &id);
    assert_eq!(seen & DrawerFeatureFlags::IS_VAULT_CLASS, 0, "the caller sees no vault-class mark");

    *racing.race.lock().unwrap() = Some((id.clone(), BTreeMap::from([(
        "operationalBitmap".to_string(), TypedValue::Bitmap(seen | DrawerFeatureFlags::IS_VAULT_CLASS))])));
    store.mutate_operational(&id, seen, "alice", None, NOW + 1).unwrap();
    assert!(racing.race.lock().unwrap().is_none(), "the race was applied");
    assert_ne!(stored_operational(inner.as_ref(), &id) & DrawerFeatureFlags::IS_VAULT_CLASS, 0,
        "the peer's vault-class mark survives the gated write");
}

/// LOCUSKIT_SPEC § 5 B-8b: a peer's accept commits as the expunge opens its
/// transaction. An accepted row is never expunged (S-3), so the expunge is
/// refused and the drawer keeps its content and state; a check that read
/// the row before its transaction would tombstone it.
#[test]
fn an_accept_racing_the_expunge_read_is_refused_by_the_gate() {
    let (inner, racing, store, id) = raced_drawer(State::Accepted);
    let result = store.expunge_gated(&id, "alice", Some("racing expunge"), NOW + 1, true,
        crate::adjectives::AdjectiveSensitivity::Secret, false);
    assert!(racing.race.lock().unwrap().is_none(), "the race was applied");
    match result {
        Err(LocusKitError::DisciplineViolation { reason, .. }) =>
            assert_eq!(reason, crate::drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL),
        other => panic!("the expunge of an accepted row went through: {other:?}"),
    }
    let row = stored_row(inner.as_ref(), &id);
    assert_eq!(i64_value_of(row.get("adjectiveBitmap")) & 63, State::Accepted.raw_value(), "still accepted");
    assert_eq!(string_value_of(row.get("content")), "racing content", "content kept");
}

/// `Drawer::adjective_sensitivity_read_up`: 0 is Normal, 1-16 Elevated,
/// 17-32 Restricted, 33 and above Secret; `adjective_sensitivity` decodes
/// every undeclared raw fail-closed to Secret.
#[test]
fn drawer_adjective_sensitivity_read_up_reads_off_tier_raws_up() {
    use crate::adjectives::AdjectiveSensitivity as S;
    let mut d = Drawer::new(&Uuid::new_v4().to_string(), "accessor", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    for (raw, tier) in [(0, S::Normal), (16, S::Elevated), (17, S::Restricted), (32, S::Restricted),
                        (40, S::Secret), (48, S::Secret), (63, S::Secret)] {
        d.adjective_bitmap = raw << 6;
        assert_eq!(d.adjective_sensitivity_read_up(), tier, "raw {raw}");
    }
    d.adjective_bitmap = 40 << 6;
    assert_eq!(d.adjective_sensitivity(), S::Secret, "the downward decode reads 40 as Secret");
}

/// LOCUSKIT_SPEC § 5 B-8b: a peer's withdrawal commits as the reanchor opens its
/// transaction. `Mutate` is a self-loop on active, pending, contested and
/// accepted, but refuses every other state, including withdrawn. The reanchor
/// is refused and the anchor is unchanged; a gate that read the row before
/// its transaction would move a withdrawn drawer.
#[test]
fn a_withdrawal_racing_the_reanchor_read_is_refused_by_the_gate() {
    let (inner, racing, store, id) = raced_drawer(State::Withdrawn);
    let audit_before = store.audit_events_for_row(&id).unwrap().len();
    let result = store.reanchor_gated(&id, None, None,
        Some(crate::estate_types::LatticeAnchor::new("530", None, None, None)), "alice", None, NOW + 1);
    assert!(racing.race.lock().unwrap().is_none(), "the race was applied");
    match result {
        Err(LocusKitError::InvalidContent(detail)) => assert!(detail.contains("reanchor rejected by gate"), "{detail}"),
        other => panic!("the reanchor of a withdrawn row went through: {other:?}"),
    }
    assert_eq!(string_value_of(stored_row(inner.as_ref(), &id).get("udcCode")), "001", "anchor unchanged");
    assert_eq!(store.audit_events_for_row(&id).unwrap().len(), audit_before, "no audit row written");
}

/// A move to another wing and room that the gate refuses (a withdrawn
/// drawer) creates no node and moves nothing. The estate has a root node,
/// so placement can create nodes: the control move of an active drawer
/// creates the wing and room.
#[test]
fn a_refused_room_move_creates_no_node() {
    let nodes = |s: &dyn Storage| s.row_store().query(crate::node_store::T_NODES, None, &[], None, None).unwrap().len();
    let with_root = |inner: &Arc<dyn Storage>| {
        crate::node_store::NodeStore::new(inner.clone(), None).create_root("Estate", NOW).unwrap();
    };

    // Control: an active drawer's move creates the wing and room nodes.
    let (inner, racing, store, id) = raced_drawer(State::Withdrawn);
    *racing.race.lock().unwrap() = None;
    with_root(&inner);
    let before = nodes(inner.as_ref());
    store.reanchor_gated(&id, Some("new-room"), Some("new-wing"), None, "alice", None, NOW + 1).unwrap();
    assert!(nodes(inner.as_ref()) > before, "the control move creates its wing and room");

    // A withdrawn drawer's move is refused before placement.
    let (inner, racing, store, id) = raced_drawer(State::Withdrawn);
    with_root(&inner);
    // Commit the withdrawal now, so the read before placement sees it.
    let (raced_id, values) = racing.race.lock().unwrap().take().unwrap();
    inner.row_store().update(T_DRAWERS, values,
        &StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(raced_id))).unwrap();
    let (nodes_before, parent_before) = (nodes(inner.as_ref()), string_value_of(stored_row(inner.as_ref(), &id).get("parent_node_id")));
    let audit_before = store.audit_events_for_row(&id).unwrap().len();
    match store.reanchor_gated(&id, Some("new-room"), Some("new-wing"), None, "alice", None, NOW + 1) {
        Err(LocusKitError::InvalidContent(detail)) => assert!(detail.contains("reanchor rejected by gate"), "{detail}"),
        other => panic!("the move of a withdrawn row went through: {other:?}"),
    }
    assert_eq!(nodes(inner.as_ref()), nodes_before, "no wing, room or chest node created");
    assert_eq!(string_value_of(stored_row(inner.as_ref(), &id).get("parent_node_id")), parent_before, "not moved");
    assert_eq!(store.audit_events_for_row(&id).unwrap().len(), audit_before, "no audit row written");
}
