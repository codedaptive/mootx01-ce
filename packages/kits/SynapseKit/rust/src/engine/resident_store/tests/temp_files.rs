// codechi:test zit
//! Per-write temp names and the stale-temp decision.

use super::*;

#[test]
fn two_temp_names_for_one_sidecar_differ() {
    let sidecar = Path::new("/scratch/estate.vectors.vec");
    let first = ResidentArrayStore::sidecar_temp_path(sidecar);
    let second = ResidentArrayStore::sidecar_temp_path(sidecar);

    assert_ne!(first, second, "each call must return a fresh path");
    let mut tokens = Vec::new();
    let mut sequences = Vec::new();
    for path in [&first, &second] {
        assert_eq!(path.parent(), Some(Path::new("/scratch")));
        let name = path.file_name().unwrap().to_str().unwrap();
        let parts: Vec<_> = name.split('.').collect();
        assert_eq!(parts.len(), 7, "unexpected temp name: {name}");
        assert_eq!(&parts[..3], &["estate", "vectors", "vec"]);
        assert_eq!(parts[3], std::process::id().to_string());
        assert_eq!(parts[4].len(), 32);
        assert!(parts[4].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        assert!(!parts[5].is_empty() && parts[5].bytes().all(|b| b.is_ascii_digit()));
        assert_eq!(parts[6], "tmp");
        tokens.push(parts[4]);
        sequences.push(parts[5]);
    }
    assert_eq!(tokens[0], tokens[1]);
    assert_ne!(sequences[0], sequences[1]);
}

#[test]
fn temp_decision_keeps_own_pid_whatever_token() {
    let calls = std::cell::RefCell::new(Vec::new());
    let probe = |pid| { calls.borrow_mut().push(pid); false };
    for candidate in [
        "estate.vectors.vec.4242.0123456789abcdef0123456789abcdef.1.tmp",
        "estate.vectors.vec.4242.ffffffffffffffffffffffffffffffff.2.tmp",
    ] {
        assert!(!ResidentArrayStore::should_discard_temp(
            candidate, "estate.vectors.vec", 4242, &probe,
        ));
    }
    assert!(calls.borrow().is_empty());
}

#[test]
fn temp_decision_keeps_a_live_other_process() {
    let calls = std::cell::RefCell::new(Vec::new());
    let probe = |pid| { calls.borrow_mut().push(pid); true };
    assert!(!ResidentArrayStore::should_discard_temp(
        "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1.tmp",
        "estate.vectors.vec", 4242, &probe,
    ));
    assert_eq!(*calls.borrow(), vec![777]);
}

#[test]
fn temp_decision_deletes_a_dead_other_process() {
    let calls = std::cell::RefCell::new(Vec::new());
    let probe = |pid| { calls.borrow_mut().push(pid); false };
    assert!(ResidentArrayStore::should_discard_temp(
        "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1.tmp",
        "estate.vectors.vec", 4242, &probe,
    ));
    assert_eq!(*calls.borrow(), vec![777]);
}

#[test]
fn temp_decision_leaves_other_sidecars_temps() {
    let calls = std::cell::RefCell::new(Vec::new());
    let probe = |pid| { calls.borrow_mut().push(pid); false };
    for candidate in [
        "other.vec.777.0123456789abcdef0123456789abcdef.1.tmp",
        "other.vec.tmp",
    ] {
        assert!(!ResidentArrayStore::should_discard_temp(
            candidate, "estate.vectors.vec", 4242, &probe,
        ), "unexpected discard: {candidate}");
    }
    assert!(calls.borrow().is_empty());
}

#[test]
fn temp_decision_leaves_unparsable_names() {
    let calls = std::cell::RefCell::new(Vec::new());
    let probe = |pid| { calls.borrow_mut().push(pid); false };
    for candidate in [
        "estate.vectors.vec.12a.0123456789abcdef0123456789abcdef.1.tmp",
        "estate.vectors.vec.777.0123456789ABCDEF0123456789ABCDEF.1.tmp",
        "estate.vectors.vec.777.0123456789abcdef0123456789abcde.1.tmp",
        "estate.vectors.vec.777.0123456789abcdef0123456789abcdef0.1.tmp",
        "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.x.tmp",
        "estate.vectors.vec.777.0123456789abcdef0123456789abcdef..tmp",
        "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1.tmpx",
        "estate.vectors.vec",
        "estate.vectors.vec.777.0123456789abcdef0123456789abcdef.1",
    ] {
        assert!(!ResidentArrayStore::should_discard_temp(
            candidate, "estate.vectors.vec", 4242, &probe,
        ), "unexpected discard: {candidate}");
    }
    assert!(calls.borrow().is_empty());
}

#[test]
fn temp_decision_leaves_pid_zero_and_out_of_range() {
    let calls = std::cell::RefCell::new(Vec::new());
    let probe = |pid| { calls.borrow_mut().push(pid); false };
    for candidate in [
        "estate.vectors.vec.0.0123456789abcdef0123456789abcdef.1.tmp",
        "estate.vectors.vec.4294967296.0123456789abcdef0123456789abcdef.1.tmp",
    ] {
        assert!(!ResidentArrayStore::should_discard_temp(
            candidate, "estate.vectors.vec", 4242, &probe,
        ), "unexpected discard: {candidate}");
    }
    assert!(calls.borrow().is_empty());
}

#[test]
fn temp_decision_deletes_the_legacy_fixed_name() {
    let calls = std::cell::RefCell::new(Vec::new());
    let probe = |pid| { calls.borrow_mut().push(pid); false };
    assert!(ResidentArrayStore::should_discard_temp(
        "estate.vectors.vec.tmp", "estate.vectors.vec", 4242, &probe,
    ));
    assert!(calls.borrow().is_empty());
}
