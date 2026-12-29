// codechi:test zit
//! Twin of Swift `DreamedTunnelRefusalTests`.

use genius_locus_kit::VerbDispatchError;
use uuid::Uuid;

use super::support::{NOW, drawer, gated, open};

// A quiesced estate refuses the write with EstateQuiesced, as Swift does,
// and nothing is written.
#[test]
fn quiesced_estate_is_refused() {
    let (mut coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    coordinator.quiesce(&handle).expect("quiesce");

    let result = coordinator.write_dreamed_tunnels(&handle, &[gated(&a, &b, Uuid::new_v4())], 1, "dreaming-daemon", NOW);

    assert!(matches!(
        result,
        Err(VerbDispatchError::EstateQuiesced { estate_uuid }) if estate_uuid == handle.estate_uuid
    ));
    assert!(coordinator.estate_for(&handle).expect("estate").all_tunnels().expect("tunnels").is_empty());
}

// A stale handle is refused before anything is read or written.
#[test]
fn closed_handle_is_refused() {
    let (mut coordinator, handle) = open();
    coordinator.close(&handle).expect("close");
    assert!(coordinator.write_dreamed_tunnels(&handle, &[], 10, "dreaming-daemon", NOW).is_err());
}
