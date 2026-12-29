//! Node writes change the fingerprint and trigger a new topology snapshot.
use locus_kit::adjectives::AdjectiveSensitivity::Normal;

use super::topology_snapshot_support::Fixture;

#[test]
fn topology_snapshot_node_write() {
    enum Write { Wing, Room, Chest, Tombstone }

    let _guard = super::serial::shared();
    for (label, write) in [
        ("empty wing", Write::Wing),
        ("empty room", Write::Room),
        ("empty chest", Write::Chest),
        ("tombstoned room", Write::Tombstone),
    ] {
        let mut f = Fixture::new();
        let drawer = f.capture("Wing", "Room", "drawer", Normal);
        let store = f.coord.lock().unwrap().estate_for(&f.handle).unwrap().node_store().unwrap().clone();
        let room = uuid::Uuid::parse_str(&drawer.parent_node_id).unwrap();
        let wing = store.get_node(room).unwrap().unwrap().parent_id.unwrap();
        let root = store.root_node().unwrap().unwrap().id;
        let doomed = if matches!(write, Write::Tombstone) {
            Some(store.create_node("Doomed", wing, 1_700_000_000_000).unwrap().id)
        } else {
            None
        };

        f.tick(0);
        assert_eq!(f.writes.lock().unwrap().len(), 1, "{label}: initial snapshot");
        let fingerprint = f.writes.lock().unwrap()[0].1.clone();
        f.tick(1);
        assert_eq!(f.writes.lock().unwrap().len(), 1, "{label}: unchanged estate must skip");

        match write {
            Write::Wing => { store.create_node("Empty wing", root, 1_700_000_002_000).unwrap(); }
            Write::Room => { store.create_node("Empty room", wing, 1_700_000_002_000).unwrap(); }
            Write::Chest => { store.create_chest(room, &"0".repeat(128), 1_700_000_002_000).unwrap(); }
            Write::Tombstone => { store.tombstone_node(doomed.unwrap(), 1_700_000_002_000).unwrap().unwrap(); }
        }
        f.tick(2);
        let writes = f.writes.lock().unwrap();
        assert_eq!(writes.len(), 2, "{label}: node write must produce a snapshot");
        assert_ne!(writes[1].1, fingerprint, "{label}: fingerprint must change");
    }
}
