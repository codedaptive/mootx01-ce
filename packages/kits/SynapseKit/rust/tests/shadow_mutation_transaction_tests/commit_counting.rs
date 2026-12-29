// codechi:test zit
//! Commit effects on byte accounting: the shadow peak counts committed bytes once,
//! from zero for a build this handle did not begin.

use super::*;

/// Peak read from another thread inside the body excludes the session's staged bytes; after
/// commit it includes them exactly once, and a later drain adds nothing.
#[test]
fn peak_during_boundary_counts_committed_only() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.begin(MODEL);
        rig.add(&inputs(MODEL, "committed", 900, 2));
        let committed = binary_bytes(2);
        let mut during = None;
        boundary(&rig.store, |rows| {
            rig.store.add_payloads_into(&inputs(MODEL, "session", 910, 3), rows)?;
            during = Some(std::thread::scope(|scope| {
                scope.spawn(|| rig.store.peak_shadow_storage_bytes(MODEL)).join().expect("peak thread")
            }));
            Ok(())
        })
        .expect("boundary commits");
        assert_eq!(during, Some(committed), "{}", rig.case("during the boundary"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), committed + binary_bytes(3), "{}", rig.case("after"));
        rig.served(MODEL);
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), committed + binary_bytes(3), "{}", rig.case("drained"));
    }
}

/// Receipt of the session's rows between PK's commit and the commit effects credits
/// nothing: peak there equals the pre-session value P, then P + B after the boundary, and
/// still P + B after further drains.
#[test]
fn receipt_before_commit_effects_does_not_double_count() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.begin(MODEL);
        rig.add(&inputs(MODEL, "committed", 1_000, 2));
        let before = binary_bytes(2);
        let window: Slot<i64> = Slot::default();
        let (store, hook_slot) = (rig.store.clone(), window.clone());
        rig.tap.arm_after_commit(Box::new(move || put(&hook_slot, store.peak_shadow_storage_bytes(MODEL))));
        boundary(&rig.store, |rows| rig.store.add_payloads_into(&inputs(MODEL, "session", 1_010, 2), rows))
            .expect("boundary commits");
        assert_eq!(taken(&window), Some(before), "{}", rig.case("between commit and effects"));
        let after = before + binary_bytes(2);
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), after, "{}", rig.case("after the boundary"));
        rig.served(MODEL);
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), after, "{}", rig.case("after a drain"));
    }
}

/// A new handle on a store with a building shadow begun earlier has no local build epoch.
/// A rolled-back session installs none; a committed session counts its bytes from zero.
#[test]
fn reopened_building_shadow_session_payload_counts_from_zero() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.begin(MODEL);
        rig.add(&inputs(MODEL, "first-handle", 1_100, 2));
        let reopened = VectorStore::open_with_hnsw_threshold(rig.storage.clone(), HNSW_THRESHOLD).expect("reopen");
        let rolled_back: Result<(), SynapseKitError> = boundary(&reopened, |rows| {
            reopened.add_payloads_into(&inputs(MODEL, "aborted", 1_110, 1), rows)?;
            Err(caller_abort())
        });
        assert_eq!(rolled_back, Err(caller_abort()), "{}", rig.case("rolled back"));
        assert_eq!(reopened.peak_shadow_storage_bytes(MODEL), 0, "{}", rig.case("no epoch installed"));
        boundary(&reopened, |rows| reopened.add_payloads_into(&inputs(MODEL, "session", 1_120, 3), rows))
            .expect("boundary commits");
        assert_eq!(reopened.peak_shadow_storage_bytes(MODEL), binary_bytes(3), "{}", rig.case("from zero"));
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), binary_bytes(2), "{}", rig.case("first handle"));
    }
}

/// SQLite only: two storage objects on one database file are needed, which InMemory cannot
/// share. Store A counts a build of G1; store B abandons G1 and begins G2. A session payload
/// on A routes to G2 and A's peak restarts from zero for it.
#[test]
fn session_payload_after_foreign_rebegin_counts_fresh() {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let path = scratch.path().join(format!("smt_{}.db", Uuid::new_v4())).to_string_lossy().to_string();
    let rig = Rig::over(Backend::Sqlite, sqlite_at(&path), scratch);
    let first = rig.begin(MODEL);
    rig.add(&inputs(MODEL, "first", 1_200, 2));
    assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), binary_bytes(2), "setup peak");
    let foreign = VectorStore::open_with_hnsw_threshold(sqlite_at(&path), HNSW_THRESHOLD).expect("second storage");
    foreign.abandon_shadow_generation(&[MODEL]).expect("foreign abandon");
    let second = foreign.begin_shadow_generation(&[MODEL]).expect("foreign begin")[MODEL];
    assert!(second > first, "the foreign begin allocates a new number");
    boundary(&rig.store, |rows| rig.store.add_payloads_into(&inputs(MODEL, "session", 1_210, 3), rows))
        .expect("boundary commits");
    assert_eq!(rig.items_at(MODEL, second), vec!["session-0", "session-1", "session-2"], "routed to G2");
    assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), binary_bytes(3), "counts fresh");
}

/// A caller-staged shadow row of G1 whose receipt is still held when a session abandons G1
/// and begins G2 credits nothing on its late arrival; G2 counts only its own bytes.
#[test]
fn abandoned_epoch_late_credit_does_not_inflate_rebuild() {
    for backend in BACKENDS {
        let rig = Rig::new(backend);
        rig.begin(MODEL);
        rig.gate.hold();
        rig.stage_committed(&inputs(MODEL, "staged", 1_300, 2));
        let begun = boundary(&rig.store, |rows| {
            rig.store.abandon_shadow_generation_into(&[MODEL], rows)?;
            rig.store.begin_shadow_generation_into(&[MODEL], rows)
        });
        assert_eq!(begun, Ok(HashMap::from([(MODEL.to_string(), 2)])), "{}", rig.case("rebuild"));
        rig.gate.release();
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), 0, "{}", rig.case("late credit dropped"));
        boundary(&rig.store, |rows| rig.store.add_payloads_into(&inputs(MODEL, "rebuild", 1_310, 1), rows))
            .expect("boundary commits");
        assert_eq!(rig.store.peak_shadow_storage_bytes(MODEL), binary_bytes(1), "{}", rig.case("own bytes only"));
    }
}
