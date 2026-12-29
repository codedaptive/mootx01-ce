use persistence_kit::{SchemaDeclaration, Storage};
use std::sync::Arc;

use crate::test_support::upgrade_recorder::UpgradeRecorder;
use super::count_rendezvous::CountRendezvous;
use super::rendezvous_count_storage::RendezvousCountStorage;

#[test]
fn forwards_upgrade_attach_once() {
    let base = Arc::new(UpgradeRecorder::default());
    let wrapper = RendezvousCountStorage {
        inner: base.clone(),
        rendezvous: Arc::new(CountRendezvous {
            parties: 1,
            state: Default::default(),
            cv: Default::default(),
        }),
    };
    wrapper.open_existing_for_upgrade(&SchemaDeclaration::new("kit", 7, vec![])).unwrap();
    assert_eq!(*base.0.lock().unwrap(), [("kit".to_string(), 7)]);
}
