use persistence_kit::{SchemaDeclaration, Storage};
use std::sync::Arc;

use crate::test_support::upgrade_recorder::UpgradeRecorder;
use super::CountingStorage;

#[test]
fn forwards_upgrade_attach_once() {
    let base = Arc::new(UpgradeRecorder::default());
    let wrapper = CountingStorage { inner: base.clone(), reads: Default::default() };
    wrapper.open_existing_for_upgrade(&SchemaDeclaration::new("kit", 7, vec![])).unwrap();
    assert_eq!(*base.0.lock().unwrap(), [("kit".to_string(), 7)]);
}
