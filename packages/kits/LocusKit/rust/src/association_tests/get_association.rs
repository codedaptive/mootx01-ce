// codechi:test zit
use super::support::open_store;
use crate::drawer_store::DrawerStore;

#[test]
fn get_miss_returns_none() {
    let store = open_store();
    assert_eq!(store.get_association("no-such-association").unwrap(), None);
}
