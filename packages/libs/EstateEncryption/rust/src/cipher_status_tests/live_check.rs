// codechi:test zut
//! V4, V5: the live engine.

use crate::*;
use super::support::*;
use crate::test_support::Scratch;

// ─────────────────────────────────────────────────────────────────────────────
// V4, V5: the live engine
// ─────────────────────────────────────────────────────────────────────────────

/// V4: a fresh database opened with a 32-byte key succeeds, and the real engine answers
/// `1` to `PRAGMA main.cipher_status`, so `require_cipher_active` passes. No seam is set.
#[test]
fn a_fresh_keyed_connection_passes_the_live_check() {
    let scratch = Scratch::new("v4");
    let path = scratch.path().join("estate.sqlite");
    let conn = open_raw(&path, Some(&KEY)).expect("a 32-byte key opens a fresh path");
    assert_eq!(require_cipher_active(&conn, "main"), Ok(()));
}

/// V5: an unkeyed connection has no cipher active; the real engine answers `0`, so
/// `require_cipher_active` refuses with `CipherInactive` for `main`. No seam is set.
#[test]
fn an_unkeyed_connection_is_refused_by_the_live_check() {
    let scratch = Scratch::new("v5");
    let path = scratch.path().join("estate.sqlite");
    let conn = open_raw(&path, None).expect("an unkeyed open succeeds");
    assert_eq!(require_cipher_active(&conn, "main"), Err(inactive("main")));
}
