// codechi:test rit
//! The clock attempt sequence: one tick per validated call. One behaviour's test
//! with the fixtures only it uses, kept in one file under 300 lines.

use std::collections::BTreeMap;
use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use persistence_kit::audit_log::AuditEvent;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::row_key_derivation::deterministic_row_key;
use persistence_kit::*;
use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;
use crate::scratch::ScratchDir;
use super::support::{NOW, HLC_NODE, Backend, BACKENDS, Open, tunnel, audit_of};

/// A native store over one estate id, so two stores over the same estate share it.
fn open_on_estate(backend: Backend, estate: Uuid) -> Open {
    let scratch = ScratchDir::new("tunnel-audit-estate");
    let path = scratch.file("tunnel_audit_estate.sqlite");
    let storage: Arc<dyn Storage> = match backend {
        Backend::InMemory => Arc::new(InMemoryStorage::with_estate(estate)),
        Backend::Sqlite => Arc::new(
            SqliteStorage::new(EstateConfiguration::new(
                estate,
                BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
            ))
            .unwrap(),
        ),
    };
    // The audit identity is read from the manifest, not the storage configuration.
    // Seed it before opening the core so every clock fixture has the same estate.
    storage.open(&locus_kit::schema::schema()).unwrap();
    storage.row_store().insert("manifest", BTreeMap::from([
        ("key".to_string(), TypedValue::Text("estate_uuid".to_string())),
        ("value".to_string(), TypedValue::Text(estate.to_string())),
    ])).unwrap();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(storage, NOW, Some(HLCGenerator::new(HLC_NODE))).unwrap(),
    );
    Open { store, _scratch: scratch }
}

/// Insert a fresh tunnel and verify its full clock and content-derived event id,
/// matching the Swift clock-attempt helper on the same stored bitmap triple.
fn assert_subsequent_insert(open: &Open, estate: Uuid, label: &str, logical: i32, now: i64) {
    let id = format!("clock-subsequent-{label}");
    let stored = open.store.add_tunnel_audited(&tunnel(&id), "clock-actor", now).unwrap();
    let event = audit_of(open.store.as_ref(), &id).into_iter().next().expect("subsequent genesis event");
    let hlc = HLC::new(now, logical, HLC_NODE);
    assert_eq!(event.hlc, hlc, "{label}: the attempt carries logical {logical}");
    assert_eq!(event.estate_uuid, estate, "{label}: the event belongs to this estate");
    assert_eq!(event.row_id, deterministic_row_key(&id), "{label}: the event identifies the stored tunnel");
    assert_eq!(event.verb, "capture", "{label}: the event is a genesis capture");
    assert_eq!(event.actor, "clock-actor", "{label}: the actor is supplied");
    assert_eq!(
        (event.after_adjective, event.after_operational, event.after_provenance),
        (stored.adjective_bitmap, stored.operational_bitmap, stored.provenance_bitmap),
        "{label}: the event carries the stored triple",
    );
    assert_eq!(event.event_id, capture_content_id(&event, estate, &id),
        "{label}: the event id is the content id of the stamped HLC");
}

/// The content id of a tunnel's genesis capture event in `estate`, from the
/// event's stamped HLC and stored triple.
fn capture_content_id(event: &AuditEvent, estate: Uuid, id: &str) -> Uuid {
    Uuid::from_u128(substrate_lib::audit_gate::content_id(
        estate.as_u128(),
        substrate_lib::verbs::RowId(deterministic_row_key(id).as_u128()),
        &event.hlc, "capture",
        (event.after_adjective, event.after_operational, event.after_provenance),
        substrate_lib::verbs::LatticeAnchor::new(event.after_lattice_anchor, event.after_lattice_qid),
    ))
}

/// Runs the attempt sequence and returns the event of its last, successful insert.
/// The sequence: an insert (one HLC send), an unretire of the clear tunnel (no-op, one
/// send), a duplicate insert (one send), an unretire of a missing id (one send), then
/// four empty-validation calls that send nothing, then the insert that is measured.
fn clock_sequence(open: &Open) -> AuditEvent {
    let store = open.store.as_ref();
    store.add_tunnel_audited(&tunnel("clock-a"), "filer-a", NOW).unwrap();
    store.unretire_tunnel_audited("clock-a", "reviewer", NOW).unwrap();
    assert!(
        matches!(store.add_tunnel_audited(&tunnel("clock-a"), "filer-a", NOW), Err(LocusKitError::InvalidContent(_))),
        "the duplicate is refused"
    );
    assert!(
        matches!(store.unretire_tunnel_audited("clock-missing", "reviewer", NOW), Err(LocusKitError::TunnelNotFound { .. })),
        "the missing id is refused"
    );
    assert!(
        matches!(store.add_tunnel_audited(&tunnel("clock-empty-actor"), "", NOW), Err(LocusKitError::InvalidContent(_))),
        "an empty insert actor is refused"
    );
    assert!(
        matches!(store.add_tunnel_audited(&tunnel(""), "filer-a", NOW), Err(LocusKitError::InvalidContent(_))),
        "an empty insert id is refused"
    );
    assert!(
        matches!(store.unretire_tunnel_audited("clock-a", "", NOW), Err(LocusKitError::InvalidContent(_))),
        "an empty unretire actor is refused"
    );
    assert!(
        matches!(store.unretire_tunnel_audited("", "reviewer", NOW), Err(LocusKitError::InvalidContent(_))),
        "an empty unretire id is refused"
    );
    store.add_tunnel_audited(&tunnel("clock-b"), "filer-a", NOW).unwrap();
    audit_of(store, "clock-b").into_iter().next().expect("the clock-b event")
}

/// Each validated call reserves one clock tick before its source transaction;
/// empty-validation failures reserve none. Mirrors Swift's sequence and checks
/// every intervening successful insert, then checks the reference sequence too.
#[test]
fn clock_attempt_sequence() {
    let now = NOW + 100_000;
    for backend in BACKENDS {
        // A fresh estate per backend: the estate clock is process-wide, and an
        // injected generator never moves it backward.
        let estate = Uuid::new_v4();
        let open = open_on_estate(backend, estate);
        let mut clear = tunnel("clock-clear");
        clear.operational_bitmap = 1 << 6;
        open.store.add_tunnel(&clear).unwrap();
        open.store.add_tunnel(&tunnel("clock-existing")).unwrap();

        assert!(matches!(
            open.store.add_tunnel_audited(&tunnel(""), "clock-actor", now),
            Err(LocusKitError::InvalidContent(_)),
        ));
        assert!(matches!(
            open.store.add_tunnel_audited(&tunnel("clock-empty-actor"), "", now),
            Err(LocusKitError::InvalidContent(_)),
        ));
        assert_subsequent_insert(&open, estate, "after-empty-add", 0, now);

        open.store.unretire_tunnel_audited("clock-clear", "clock-actor", now).unwrap();
        assert_subsequent_insert(&open, estate, "after-clear-no-op", 2, now);

        assert!(matches!(
            open.store.add_tunnel_audited(&tunnel("clock-existing"), "clock-actor", now),
            Err(LocusKitError::InvalidContent(_)),
        ));
        assert_subsequent_insert(&open, estate, "after-duplicate", 4, now);

        assert!(matches!(
            open.store.unretire_tunnel_audited("clock-missing", "clock-actor", now),
            Err(LocusKitError::TunnelNotFound { .. }),
        ));
        assert_subsequent_insert(&open, estate, "after-missing", 6, now);

        assert!(matches!(
            open.store.unretire_tunnel_audited("", "clock-actor", now),
            Err(LocusKitError::InvalidContent(_)),
        ));
        assert!(matches!(
            open.store.unretire_tunnel_audited("clock-clear", "", now),
            Err(LocusKitError::InvalidContent(_)),
        ));
        assert_subsequent_insert(&open, estate, "after-empty-unretire", 7, now);
    }

    let mut reference = HLCGenerator::new(HLC_NODE);
    let expected = (0..5).map(|_| reference.send(NOW).expect("the reference clock draws")).last().expect("five sends");
    for backend in BACKENDS {
        let estate = Uuid::new_v4();
        let first = clock_sequence(&open_on_estate(backend, estate));
        let second = clock_sequence(&open_on_estate(backend, estate));
        assert_eq!(first.hlc, expected, "{backend:?}: the clock after four consuming attempts");
        // The second store shares the estate's clock: its injected fresh
        // generator does not move the clock back, so its five sends follow
        // the first store's five (logical 5..=9).
        assert_eq!(second.hlc, HLC::new(NOW, 9, HLC_NODE), "{backend:?}: the second store continues the estate clock");
        for (label, event) in [("first", &first), ("second", &second)] {
            assert_eq!(event.event_id, capture_content_id(event, estate, "clock-b"),
                "{backend:?}: the {label} store's event id is the content id of its stamp");
        }
    }
}
