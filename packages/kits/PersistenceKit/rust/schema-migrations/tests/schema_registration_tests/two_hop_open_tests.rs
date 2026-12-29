// codechi:test zit

use super::open_support::{open_successful_nil_start, registered};
use super::target_support::{label_index, successful_ladder, KIT};

#[test]
fn nil_start_two_hop_open_registers_the_target_version() {
    let Some(fx) = open_successful_nil_start("nil_start_two_hop_open_registers_the_target_version") else { return };
    assert_eq!(
        registered(&fx.storage).version,
        3,
        "a nil-start open with two committing hops registers the target's version"
    );
    assert_eq!(
        registered(&fx.storage).kit_id,
        KIT,
        "a nil-start open with two committing hops registers the target's kit id"
    );
}

#[test]
fn nil_start_two_hop_open_registers_the_target_ladder() {
    let Some(fx) = open_successful_nil_start("nil_start_two_hop_open_registers_the_target_ladder") else { return };
    assert_eq!(
        format!("{:?}", registered(&fx.storage).migrations),
        format!("{:?}", successful_ladder()),
        "a nil-start open with two committing hops registers the target's full ladder"
    );
    assert_eq!(
        registered(&fx.storage).kit_id,
        KIT,
        "a nil-start open with two committing hops registers the target's kit id"
    );
}

#[test]
fn nil_start_two_hop_open_registers_the_target_indices() {
    let Some(fx) = open_successful_nil_start("nil_start_two_hop_open_registers_the_target_indices") else { return };
    assert_eq!(
        format!("{:?}", registered(&fx.storage).indices),
        format!("{:?}", vec![label_index()]),
        "a nil-start open with two committing hops registers the target's indices"
    );
    assert_eq!(
        registered(&fx.storage).kit_id,
        KIT,
        "a nil-start open with two committing hops registers the target's kit id"
    );
}
