// codechi:test zut

use observer_sink::StatsStore;

#[test]
fn schema_version() {
    assert_eq!(StatsStore::SCHEMA_VERSION, 7);
}
