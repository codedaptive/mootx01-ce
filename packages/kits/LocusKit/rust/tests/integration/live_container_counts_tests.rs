// codechi:test integration
use super::room_members_fixture::Fixture;

#[test]
fn live_container_counts_many_containers() {
    let fixture = Fixture::new();
    let counts = fixture.estate.live_container_counts().unwrap();

    assert_eq!(*fixture.groups.lock().unwrap(), ["drawers"]);
    assert!(fixture.reads.lock().unwrap().is_empty());
    assert_eq!(counts.len(), 5);
    assert!(!counts.contains_key("ABCDEF01-2345-6789-ABCD-EF0123456789"));
    for key in ["Odd-Key", "odd-key", "AbCdEf01-2345-6789-aBcD-eF0123456789"] {
        assert_eq!(counts.get(key), Some(&1));
        assert_eq!(counts.get(key), Some(&fixture.estate.live_drawer_count(key).unwrap()));
    }
    for key in [&fixture.room, &fixture.chest] {
        assert_eq!(counts.get(key), Some(&2));
        assert_eq!(counts.get(key), Some(&fixture.estate.live_drawer_count(key).unwrap()));
        assert!(!counts.contains_key(&key.to_lowercase()));
    }
    assert!(!counts.contains_key(&fixture.empty));
    assert_eq!(fixture.estate.live_drawer_count(&fixture.empty).unwrap(), 0);
    for container in fixture.estate.containers_in("w", "study").unwrap() {
        assert_eq!(counts.get(&container.chest_node_id), Some(&container.count));
    }
}

#[test]
fn live_container_counts_empty_estate() {
    let (estate, _scratch) = Fixture::empty_estate();
    assert!(estate.live_container_counts().unwrap().is_empty());
}
