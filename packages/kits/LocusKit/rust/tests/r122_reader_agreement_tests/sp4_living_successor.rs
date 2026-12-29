// codechi:test rit
//! Liveness: `living_successor_in_lineage` admits Cluster A only, on both stores.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use persistence_kit::*;

use super::support::*;

// --- Living successor in lineage ---------------------------------------------

/// A UUID string for a liveness drawer. `add_drawer` refuses ids that are not UUIDs,
/// so the liveness fixtures cannot use readable labels for drawer ids.
fn sp4_uuid(n: i64) -> String {
    format!("00000000-0000-4000-8000-{n:012x}")
}

/// Places one successor on each state raw through `DrawerStore` and asks
/// `living_successor_in_lineage` for it. Each successor gets its own lineage, so
/// the lookup answers for that one drawer. Returns the mismatch lines, empty when
/// the reader agrees with the ruling.
fn sp4_successor_mismatches(label: &str, store: &dyn DrawerStore, storage: &dyn Storage) -> Vec<String> {
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        let drawer = Drawer::new(
            sp4_uuid(0x700 + raw),
            format!("sp4 v7 successor raw {raw}"),
            SP4_PARENT,
            "sp4-fixture",
            NOW,
            "sp4-test",
        );
        let lineage = drawer.lineage_id.to_string();
        store.add_drawer(&drawer, NOW).expect("add successor");
        let persisted = store
            .get_drawer(&drawer.id)
            .expect("get successor")
            .expect("successor present");
        if persisted.lineage_id != drawer.lineage_id {
            mismatches.push(format!("{label} add_drawer: lineage of raw {raw} is not persisted"));
        }
        write_bitmap(storage, "drawers", &drawer.id, "adjectiveBitmap", raw);
        let found = store
            .living_successor_in_lineage(&lineage, &sp4_uuid(0x7ff))
            .expect("living_successor_in_lineage");
        let expected = SP4_LIVING_RAWS.contains(&raw).then(|| drawer.id.clone());
        if found != expected {
            mismatches.push(format!(
                "{label} living_successor_in_lineage: successor at raw {raw} is {found:?}, ruling expects {expected:?}"
            ));
        }
    }
    mismatches
}

/// `living_successor_in_lineage` on the in-memory store. Only Cluster A is
/// living, so the lookup returns the successor for raws 0 to 3 and nothing for any
/// other raw.
#[test]
fn sp4_v7_living_successor_in_lineage_admits_cluster_a_only_in_memory() {
    let (store, _estate, storage) = in_memory_estate("sp4-v7-memory");
    let mismatches = sp4_successor_mismatches("in-memory", &*store, storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// `living_successor_in_lineage`, the same reader on the SQLite store.
#[test]
fn sp4_v7_living_successor_in_lineage_admits_cluster_a_only_sqlite() {
    let f = fixture();
    let mismatches = sp4_successor_mismatches("sqlite", &*f.store, f.storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
