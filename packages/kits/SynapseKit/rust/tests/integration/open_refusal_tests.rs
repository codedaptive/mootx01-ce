// codechi:test zit

use crate::support::open_refusal_rig::assert_refused_on_open;

#[test]
fn older_store_is_refused_on_open() {
    assert_refused_on_open("SynapseKit", 6);
}

#[test]
fn former_id_store_is_refused_on_open() {
    assert_refused_on_open("VectorKit", 0);
}
