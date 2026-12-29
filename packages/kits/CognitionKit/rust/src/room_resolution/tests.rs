// codechi:test zit
use super::*;
use std::cell::Cell;
use std::collections::HashMap;

#[test]
fn cleans_ids() {
    let got = distinct_parent_ids([Some(""), Some("a"), Some("a"), None]);
    assert_eq!(got, vec!["a".to_string()]);
}

#[test]
fn sorts_ids() {
    let got = distinct_parent_ids([Some("c"), Some("a"), Some("b"), Some("a")]);
    assert_eq!(got, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
}

#[test]
fn empty_skips_resolver() {
    let calls = Cell::new(0);
    let names = resolve_room_names_with([None, Some("")], |_| {
        calls.set(calls.get() + 1);
        Ok::<_, &str>(HashMap::new())
    })
    .expect("empty ids resolve successfully");
    assert!(names.is_empty());
    assert_eq!(calls.get(), 0, "the resolver must not be called for an empty id list");
}

#[test]
fn resolver_gets_clean_ids() {
    let calls = Cell::new(0);
    let names = resolve_room_names_with([Some("b"), Some(""), Some("a"), Some("b")], |list| {
        calls.set(calls.get() + 1);
        assert_eq!(list, ["a".to_string(), "b".to_string()]);
        Ok::<_, &str>(HashMap::from([("a".to_string(), ("w".to_string(), "ledger".to_string()))]))
    })
    .expect("resolver succeeds");
    assert_eq!(calls.get(), 1);
    assert_eq!(names.get("a").map(|(_, r)| r.as_str()), Some("ledger"));
    assert_eq!(names, HashMap::from([("a".to_string(), ("w".to_string(), "ledger".to_string()))]));
}

#[test]
fn resolver_error_is_unchanged() {
    let calls = Cell::new(0);
    let names = resolve_room_names_with([Some("a")], |_| {
        calls.set(calls.get() + 1);
        Err("node read failed")
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(names, Err("node read failed"));
}

#[test]
fn empty_skips_failing_resolver() {
    let calls = Cell::new(0);
    let names = resolve_room_names_with([None, Some("")], |_| {
        calls.set(calls.get() + 1);
        Err("node read failed")
    })
    .expect("empty ids resolve successfully");
    assert!(names.is_empty());
    assert_eq!(calls.get(), 0);
}
