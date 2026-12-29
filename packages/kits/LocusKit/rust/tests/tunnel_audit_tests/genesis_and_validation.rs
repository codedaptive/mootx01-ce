// codechi:test zit
//! The genesis event's actor, clock and stamped triple, and empty id and actor refusals.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::node_store::NodeStore;
use uuid::Uuid;
use super::support::{NOW, Backend, BACKENDS, open, tunnel, retired_on_insert, tunnel_row, audit_of, audit_total, install_observer};

/// A room in a root -> Wing -> Room tree on the store's own storage.
fn room(store: &dyn DrawerStore) -> String {
    let nodes = NodeStore::new(store.storage().expect("storage must be available"), None);
    let root = nodes.create_root("Estate", NOW).unwrap();
    let wing = nodes.create_node("Wing", root.id, NOW).unwrap();
    let room = nodes.create_node("Room", wing.id, NOW).unwrap();
    room.id.to_string()
}

/// A drawer in `room` filed at sensitivity tier `tier`; returns its id.
fn drawer_at(store: &dyn DrawerStore, room: &str, tier: i64) -> String {
    let id = Uuid::new_v4().to_string();
    let mut drawer = Drawer::new(id.clone(), format!("drawer at tier {tier}"), room, "test", NOW, "test-model");
    drawer.udc_code = "001".to_owned();
    drawer.adjective_bitmap = tier << 6;
    store.add_drawer(&drawer, NOW).unwrap();
    id
}

/// The insert's event names the caller as actor and the call's `now` as its physical
/// time, and carries the stamped stored triple: the endpoint tier, read up to the
/// highest endpoint, is in the genesis event. The observer's finish gets the same `now`.
#[test]
fn actor_clock_and_stamped_genesis() {
    for backend in BACKENDS {
        let open = open(backend);
        let room_id = room(open.store.as_ref());
        let elevated = drawer_at(open.store.as_ref(), &room_id, 16);
        let restricted = drawer_at(open.store.as_ref(), &room_id, 32);
        let mut t = tunnel("genesis");
        t.source_drawer_id = Some(elevated);
        t.target_drawer_id = Some(restricted);

        let stored = open
            .store
            .add_tunnel_audited(&t, "dream-daemon", NOW + 42)
            .unwrap_or_else(|e| panic!("{backend:?}: insert refused: {e:?}"));
        assert_eq!((stored.adjective_bitmap >> 6) & 63, 32, "{backend:?}: the highest endpoint tier is stamped");

        let events = audit_of(open.store.as_ref(), "genesis");
        assert_eq!(events.len(), 1, "{backend:?}: one genesis event");
        let event = &events[0];
        assert_eq!(event.verb, "capture", "{backend:?}: capture verb");
        assert_eq!(event.actor, "dream-daemon", "{backend:?}: actor supplied");
        assert_eq!(event.hlc.physical_time, NOW + 42, "{backend:?}: clock is the call's now");
        assert_eq!(event.before_adjective, None, "{backend:?}: no prior adjective");
        assert_eq!(event.before_operational, None, "{backend:?}: no prior operational");
        assert_eq!(event.before_provenance, None, "{backend:?}: no prior provenance");
        assert_eq!(event.before_lattice_anchor, None, "{backend:?}: null prior anchor");
        assert_eq!(event.before_lattice_qid, None, "{backend:?}: null prior qid");
        assert_eq!(event.after_adjective, stored.adjective_bitmap, "{backend:?}: stamped adjective");
        assert_eq!(event.after_operational, stored.operational_bitmap, "{backend:?}: stored operational");
        assert_eq!(event.after_provenance, stored.provenance_bitmap, "{backend:?}: stored provenance");
    }

    // The observer's finish receives the call's `now`, not the wall clock.
    let open = open(Backend::InMemory);
    let finish_nows = install_observer(open.store.as_ref(), false);
    open.store.add_tunnel_audited(&tunnel("clocked"), "filer-a", NOW + 77).unwrap();
    assert_eq!(*finish_nows.lock().unwrap(), vec![NOW + 77], "the explicit clock reaches finish");
}

/// An empty actor or an empty id is refused as InvalidContent, with nothing written
/// and no event, on both backends.
#[test]
fn empty_id_and_actor_refused() {
    for backend in BACKENDS {
        let open = open(backend);
        let total = audit_total(open.store.as_ref());
        match open.store.add_tunnel_audited(&tunnel("no-actor"), "", NOW + 43) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: an empty actor is InvalidContent, got {other:?}"),
        }
        match open.store.add_tunnel_audited(&tunnel(""), "filer-a", NOW + 44) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: an empty id is InvalidContent, got {other:?}"),
        }
        assert!(open.store.get_tunnel("no-actor").unwrap().is_none(), "{backend:?}: no row for the empty actor");
        assert!(audit_of(open.store.as_ref(), "no-actor").is_empty(), "{backend:?}: no event for the empty actor");
        assert!(open.store.get_tunnel("").unwrap().is_none(), "{backend:?}: no row for the empty id");
        // An empty id has no deterministic row key; inspect the entire log instead.
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event for either refusal");

        // Empty unretire id and actor are refused as InvalidContent, with the row and log unchanged.
        let retired = "empty-retired";
        open.store.add_tunnel_audited(&retired_on_insert(retired), "filer-a", NOW + 45).unwrap();
        let row = tunnel_row(open.store.as_ref(), retired);
        let total = audit_total(open.store.as_ref());
        match open.store.unretire_tunnel_audited(retired, "", NOW + 46) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: an empty unretire actor is InvalidContent, got {other:?}"),
        }
        match open.store.unretire_tunnel_audited("", "reviewer", NOW + 46) {
            Err(LocusKitError::InvalidContent(_)) => {}
            other => panic!("{backend:?}: an empty unretire id is InvalidContent, got {other:?}"),
        }
        assert_eq!(tunnel_row(open.store.as_ref(), retired), row, "{backend:?}: the seeded row is unchanged");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: no event for either unretire refusal");
    }
}
