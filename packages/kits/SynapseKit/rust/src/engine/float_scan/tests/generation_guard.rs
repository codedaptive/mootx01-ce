// codechi:test zut
//! `scan_under_stable_serving_generation`.

use super::*;

#[test]
fn generation_guard_returns_the_stable_scan() {
    let mut reads = 0;
    let out = scan_under_stable_serving_generation::<_, ()>(
        3,
        || {
            reads += 1;
            Ok(7)
        },
        |g| Ok(g * 2),
    )
    .unwrap();
    assert_eq!(out, Some((7, 14)));
    // One read before the scan, one after.
    assert_eq!(reads, 2);
}

#[test]
fn generation_guard_rescans_after_a_flip_and_gives_up_after_the_budget() {
    // The generation moves once during the first scan: the second attempt is stable.
    let mut calls = vec![1i64, 2, 2, 2].into_iter();
    let mut scans = Vec::new();
    let out = scan_under_stable_serving_generation::<_, ()>(
        3,
        || Ok(calls.next().unwrap()),
        |g| {
            scans.push(g);
            Ok(g)
        },
    )
    .unwrap();
    assert_eq!(out, Some((2, 2)));
    assert_eq!(scans, vec![1, 2]);

    // A generation that never settles exhausts the attempts.
    let mut n = 0i64;
    let out = scan_under_stable_serving_generation::<_, ()>(
        3,
        || {
            n += 1;
            Ok(n)
        },
        |g| Ok(g),
    )
    .unwrap();
    assert_eq!(out, None);
}
