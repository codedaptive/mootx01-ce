// codechi:test zit
use super::*;
use super::support::names;
use crate::room_divergence::support::keys;
use std::cell::Cell;

#[test]
fn aligned_minds_converge() {
    let d = divergence_resolving(
        &keys(&["a1", "a1"]),
        &keys(&["b1"]),
        |_| Ok(names(&[("a1", "philosophy")])),
        |_| Ok(names(&[("b1", "philosophy")])),
    )
    .expect("resolves");
    assert!(d.divergence.jensen_shannon.abs() < 1e-6, "got {}", d.divergence.jensen_shannon);
    assert_eq!((d.a_count, d.b_count), (2, 1));
}

#[test]
fn unresolved_node_falls_back_to_parent_id() {
    // Keys a = {x, y}, b = {x, x}: p = [0.5, 0.5], q = [1, 0], so JS > 0.
    // An "" fallback would key every drawer "" and give 0.
    let d = divergence_resolving(
        &keys(&["x", "y"]),
        &keys(&["x", "x"]),
        |_| Ok(HashMap::new()),
        |_| Ok(HashMap::new()),
    )
    .expect("resolves");
    assert!(d.divergence.jensen_shannon > 0.1, "got {}", d.divergence.jensen_shannon);
    assert_eq!((d.a_count, d.b_count), (2, 2));

    // Shared parents a = b = {x, x}: both sides key every drawer "x", so
    // JS = 0. Keying that differs per drawer would split them and give JS > 0.
    let d = divergence_resolving(
        &keys(&["x", "x"]),
        &keys(&["x", "x"]),
        |_| Ok(HashMap::new()),
        |_| Ok(HashMap::new()),
    )
    .expect("resolves");
    assert!(d.divergence.jensen_shannon.abs() < 1e-5, "got {}", d.divergence.jensen_shannon);
    assert_eq!((d.a_count, d.b_count), (2, 2));
}

#[test]
fn empty_estate_is_guarded() {
    let calls = Cell::new(0);
    let failing = |_: &[String]| -> Result<HashMap<String, (String, String)>, SubstrateError> {
        calls.set(calls.get() + 1);
        Err(SubstrateError::new("try_resolve_drawer_node_names", "must not be called"))
    };
    let d = divergence_resolving(&keys(&["a1", "a2"]), &[], failing, failing).expect("guarded");
    assert_eq!(d.divergence.jensen_shannon, 0.0);
    assert_eq!(d.divergence.kl_divergence, 0.0);
    assert_eq!((d.a_count, d.b_count), (2, 0));
    let d = divergence_resolving(&[], &keys(&["b1"]), failing, failing).expect("guarded");
    assert_eq!((d.a_count, d.b_count), (0, 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn resolver_error_propagates() {
    let err = SubstrateError::new("try_resolve_drawer_node_names", "node read failed");
    let got = divergence_resolving(
        &keys(&["a1"]),
        &keys(&["b1"]),
        |_| Ok(names(&[("a1", "philosophy")])),
        |_| Err(err.clone()),
    );
    assert_eq!(got, Err(err));
}
