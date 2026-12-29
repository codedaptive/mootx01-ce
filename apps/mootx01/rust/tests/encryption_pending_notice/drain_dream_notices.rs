// codechi:test rit

use super::estate_setup::{plaintext_estate, plaintext_with_key_and_no_manifest};
use super::notices::NOTICE;
use super::scratch::{run, stderr_of, Scratch, ESTATE};

#[test]
fn drain_names_a_pending_estate_on_stderr() {
    let s = Scratch::new();
    plaintext_with_key_and_no_manifest(&s);
    let out = run(&s, &["drain", "--db", ESTATE]);
    assert!(
        stderr_of(&out).contains(&format!("mootx01 drain: {NOTICE}")),
        "drain names the pending estate on stderr:\n{}",
        stderr_of(&out)
    );
    assert!(out.status.success(), "drain on a pending estate exits 0:\n{}", stderr_of(&out));
}

/// (7) `drain` with no key names nothing.
#[test]
fn drain_without_a_key_names_nothing() {
    let s = Scratch::new();
    plaintext_estate(&s, false);
    let out = run(&s, &["drain", "--db", ESTATE]);
    assert!(
        !stderr_of(&out).contains(NOTICE),
        "no key, no notice on drain:\n{}",
        stderr_of(&out)
    );
}

#[test]
fn dream_names_a_pending_estate_on_stderr() {
    let s = Scratch::new();
    plaintext_with_key_and_no_manifest(&s);
    let out = run(&s, &["dream", "--db", ESTATE]);
    assert!(
        stderr_of(&out).contains(&format!("mootx01 dream: {NOTICE}")),
        "dream names the pending estate on stderr:\n{}",
        stderr_of(&out)
    );
    assert!(out.status.success(), "dream on a pending estate exits 0:\n{}", stderr_of(&out));
}

/// (9) `dream` with no key names nothing.
#[test]
fn dream_without_a_key_names_nothing() {
    let s = Scratch::new();
    plaintext_estate(&s, false);
    let out = run(&s, &["dream", "--db", ESTATE]);
    assert!(
        !stderr_of(&out).contains(NOTICE),
        "no key, no notice on dream:\n{}",
        stderr_of(&out)
    );
}
