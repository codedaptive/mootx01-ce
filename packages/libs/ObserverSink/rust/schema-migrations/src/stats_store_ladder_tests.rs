// codechi:test zut
use super::stats_store_ladder;
use observer_sink::StatsStore;

#[test]
fn every_ladder_ends_at_its_declared_version() {
    let ladder = stats_store_ladder();
    assert!(StatsStore::schema().migrations.is_empty());
    assert_eq!(
        ladder.migrations.iter().map(|hop| hop.from_version).collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        ladder.migrations.iter().map(|hop| hop.to_version).collect::<Vec<_>>(),
        vec![2, 3, 4, 5, 6, 7]
    );
    assert_eq!(ladder.version, 7);
    assert!(ladder.ladder_ends_at_declared_version());
}
