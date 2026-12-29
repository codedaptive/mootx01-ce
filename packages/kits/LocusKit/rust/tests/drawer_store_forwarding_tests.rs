// codechi:test zit
//! Exercise selected `DrawerStore` counts, flag, tunnel review, and subject-debt
//! methods on SQLite through `Estate` and an `Arc<dyn DrawerStore>` used as a
//! generic store. The assertions check results for these inputs, including that
//! selected calls do not reach a refusing default (LOCUSKIT_SPEC § DRAWER_STORE_FORWARDING).

use std::sync::Arc;

use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;

// ---------------------------------------------------------------------------
// The forwarded methods, working on SQLite
// ---------------------------------------------------------------------------

const NOW: i64 = 1_700_000_000;

/// A SQLite file in a per-test scratch directory. The directory is removed on
/// drop, taking the file and its `-wal` / `-shm` siblings with it, on pass and
/// on panic. `_scratch` is the last field, so it drops after `path`.
struct TempDb {
    path: String,
    _scratch: ScratchDir,
}

impl TempDb {
    fn new() -> Self {
        let scratch = ScratchDir::new("forwarding");
        let path = scratch.file("forwarding.db");
        TempDb {
            path,
            _scratch: scratch,
        }
    }
}

/// Opens an estate on a fresh SQLite store in `db`. The store is returned
/// alongside the estate, and both are declared after `db` at every call site,
/// so they drop before the scratch directory is removed.
fn sqlite_estate(db: &TempDb) -> (Estate, Arc<dyn DrawerStore>) {
    let store: Arc<dyn DrawerStore> = Arc::new(SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).expect("open SQLite estate"));
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).expect("create estate");
    (estate, store)
}

/// What a caller generic over `S: DrawerStore` sees, for `S =
/// Arc<dyn DrawerStore>` (the shape the autonomic governor's sinks take).
fn counts<S: DrawerStore>(store: &S) -> (usize, usize, usize, usize) {
    (
        store.count_tunnel_rows().expect("count_tunnel_rows"),
        store.count_kg_fact_rows().expect("count_kg_fact_rows"),
        store.count_node_rows().expect("count_node_rows"),
        store.count_tombstoned_node_rows().expect("count_tombstoned_node_rows"),
    )
}

fn flag<S: DrawerStore>(store: &S, id: &str) -> usize {
    store.set_anomalous_flag(id, true, NOW).expect("set_anomalous_flag")
}

fn subject_debt<S: DrawerStore>(store: &S) -> usize {
    store.count_subject_debt_for_producer(&[], None).expect("count_subject_debt_for_producer")
        + store.subject_debt_batch_for_producer(10, &[], None).expect("subject_debt_batch_for_producer").len()
        + store.count_subject_refused("forwarding-test").expect("count_subject_refused")
}

/// The counts, flag and review methods, through `Estate` and through an
/// `Arc<dyn DrawerStore>` used as a generic store. A missing forward would reach
/// the trait default and refuse.
#[test]
fn counts_flag_and_review_work_through_estate_and_a_generic_arc() {
    let db = TempDb::new();
    let (estate, store) = sqlite_estate(&db);
    assert_eq!(estate.count_tunnel_rows().unwrap(), 0);
    assert_eq!(estate.count_kg_fact_rows().unwrap(), 0);
    assert_eq!(estate.count_node_rows().unwrap(), 1);
    assert_eq!(estate.count_tombstoned_node_rows().unwrap(), 0);
    assert_eq!(counts(&store), (0, 0, 1, 0));
    // Nothing named: the write finds no drawer and reports 0, never a refusal.
    assert_eq!(estate.set_anomalous_flag("no-such-drawer", true, NOW).unwrap(), 0);
    assert_eq!(flag(&store, "no-such-drawer"), 0);
    // A tunnel that does not exist is reported as such, not as "not implemented".
    let err = store.respond_to_tunnel("no-such-tunnel", true, "owner", None, NOW).unwrap_err();
    assert!(!format!("{err:?}").contains("not implemented"), "respond_to_tunnel reached the trait default: {err:?}");
    let err = estate.respond_to_tunnel("no-such-tunnel", true, "owner", None, NOW).unwrap_err();
    assert!(!format!("{err:?}").contains("not implemented"), "respond_to_tunnel reached the trait default: {err:?}");
}

/// The subject-debt family on SQLite, through `Estate` and through a generic
/// `Arc<dyn DrawerStore>`.
#[test]
fn subject_debt_family_works_on_sqlite_through_estate_and_a_generic_arc() {
    let db = TempDb::new();
    let (estate, store) = sqlite_estate(&db);
    assert_eq!(estate.count_subject_refused("forwarding-test").unwrap(), 0);
    let debt = estate.count_subject_debt_for_producer(&[], None).unwrap();
    assert_eq!(estate.subject_debt_batch_for_producer(10, &[], None).unwrap().len(), debt.min(10));
    assert_eq!(subject_debt(&store), debt + debt.min(10));
    // Refusing a drawer that does not exist writes nothing and is not a refusal of the call.
    let marked = estate.mark_subject_refused("no-such-drawer", "forwarding-test", "probe", NOW);
    assert!(!format!("{marked:?}").contains("not implemented"), "mark_subject_refused reached the trait default: {marked:?}");
}
