// codechi:test zit
//! Twin of Swift `staleHandleDeferralBeginAndEndRefuse`
//! (Tests/GeniusLocusKitTests/FactVectorLifecycleTests+StaleHandle.swift): a refused begin writes no depth.
//! It reads `deferred_fact_vectors`, which is `pub(crate)`, so it stays a lib test.

use super::{support::open_one, *};

#[test]
fn refused_begin_leaves_no_depth() {
    let mut failures = Vec::new();
    for state in ["closed", "never opened"] {
        let (mut kit, closed) = open_one();
        kit.close(&closed).unwrap();
        let handle = if state == "closed" { closed } else { EstateHandle::new([7; 16], 0, 100).unwrap() };
        let got = kit.begin_deferred_fact_vectors(&handle);
        let depth = kit.deferred_fact_vectors.borrow().contains_key(&handle);
        if got != Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid }) || depth {
            failures.push(format!("{state}: got {got:?}, depth written={depth}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
