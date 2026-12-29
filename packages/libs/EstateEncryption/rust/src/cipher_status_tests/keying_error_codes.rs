// codechi:test zut
//! V9, V10: keying errors carry result codes. `K334_LOCK` and both of its users are here,
//! so the one lock serialises every use of the process-wide auto extension.

use crate::*;
use super::support::*;
use crate::test_support::Scratch;
use rusqlite::ffi;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::Mutex;

// ─────────────────────────────────────────────────────────────────────────────
// V9: keying errors carry result codes
// ─────────────────────────────────────────────────────────────────────────────
//
// An auto extension is process-wide, so it is made safe against the parallel tests of
// this crate three ways. It installs its authorizer only on a connection whose main
// filename carries `K334_MARKER`, a name no other test uses; every other connection in
// the process is left alone. It is registered only for the duration of the one open,
// by a guard that cancels it on drop (also on a panic). And the test holds
// `K334_LOCK`, so two uses of the extension never overlap.
//
// `sqlite3_auto_extension` calls `sqlite3_initialize()` itself when no initialisation has
// run, and that implicit call records nothing (SPEC § 5.0). V9 and V10 may be the
// first SQLite use in the process, as in a filtered run of one of them. So each guard's
// `install` first reads the recorded initialisation through `live_initialisation_first`,
// which fails the test without registering anything when that result is not `SQLITE_OK`.
// It then checks that the result is recorded before it calls `sqlite3_auto_extension`.

/// The marker in the file name of the one database the authorizer applies to.
const K334_MARKER: &[u8] = b"k334-deny-key-";

/// Serializes every use of the auto extension.
static K334_LOCK: Mutex<()> = Mutex::new(());

/// The authorizer: denies the `key` pragma and allows everything else.
unsafe extern "C" fn deny_key_pragma(
    _: *mut c_void,
    action: c_int,
    name: *const c_char,
    _: *const c_char,
    _: *const c_char,
    _: *const c_char,
) -> c_int {
    if action == ffi::SQLITE_PRAGMA && !name.is_null() && CStr::from_ptr(name).to_bytes() == b"key" {
        ffi::SQLITE_DENY
    } else {
        ffi::SQLITE_OK
    }
}

#[inline(never)]
unsafe extern "C" fn install_key_pragma_denial<P>(
    db: *mut ffi::sqlite3,
    _: *mut P,
    _: *const ffi::sqlite3_api_routines,
) -> c_int {
    let filename = ffi::sqlite3_db_filename(db, b"main\0".as_ptr().cast());
    if !filename.is_null()
        && CStr::from_ptr(filename)
            .to_bytes()
            .windows(K334_MARKER.len())
            .any(|window| window == K334_MARKER)
    {
        ffi::sqlite3_set_authorizer(db, Some(deny_key_pragma), std::ptr::null_mut())
    } else {
        ffi::SQLITE_OK
    }
}

/// Reads the live SQLite initialisation before a test registers an auto extension: the twin of
/// the Swift port's `liveInitialisationFirst`. `sqlite_initialize_result()` records the
/// `sqlite3_initialize()` result of its own first call, which is the process's first
/// initialisation only when nothing unrouted initialised SQLite earlier, and every open routed
/// through `sqlite_open_v2` reads that recorded result. It reads the live result, not the test
/// seam. The assertion fails the test here, with the recorded code and before anything is
/// registered, when that recorded initialisation failed.
fn live_initialisation_first() {
    let rc = sqlite_initialize_result();
    assert_eq!(
        rc,
        ffi::SQLITE_OK,
        "SQLite did not initialise before the auto extension was registered: rc {rc}"
    );
}

/// Asserts that `sqlite_initialize_result()` has already recorded its first call's result in
/// `SQLITE_INITIALIZE_RESULT`, so that first call and its recorded result precede the
/// `sqlite3_auto_extension` call that follows. Each `install` calls it immediately before it
/// registers, after `live_initialisation_first`. It fails if that read is ever removed or moved
/// after the registration, unless an earlier `sqlite_initialize_result()` call in the process
/// already recorded the result.
fn assert_initialisation_recorded() {
    assert!(
        SQLITE_INITIALIZE_RESULT.get().is_some(),
        "the auto extension would be registered before this process recorded its first sqlite3_initialize() result"
    );
}

/// Holds the auto extension registered. Dropping it cancels the extension, so a panic in
/// the test cannot leave it registered for the rest of the process.
struct KeyPragmaDenial;

impl KeyPragmaDenial {
    /// Registers the extension. Connections opened from here on, and only those whose
    /// main filename carries the marker, have the `key` pragma denied.
    fn install() -> KeyPragmaDenial {
        live_initialisation_first();
        assert_initialisation_recorded();
        let rc = unsafe { ffi::sqlite3_auto_extension(Some(install_key_pragma_denial)) };
        assert_eq!(rc, ffi::SQLITE_OK, "register the key-pragma denial auto extension");
        KeyPragmaDenial
    }
}

impl Drop for KeyPragmaDenial {
    fn drop(&mut self) {
        unsafe {
            ffi::sqlite3_cancel_auto_extension(Some(install_key_pragma_denial));
        }
    }
}

/// The authorizer for V10: denies the `cipher_status` pragma and allows everything else, `key`
/// included. The status query is then refused at prepare with `SQLITE_AUTH`.
unsafe extern "C" fn deny_cipher_status_pragma(
    _: *mut c_void,
    action: c_int,
    name: *const c_char,
    _: *const c_char,
    _: *const c_char,
    _: *const c_char,
) -> c_int {
    if action == ffi::SQLITE_PRAGMA && !name.is_null() && CStr::from_ptr(name).to_bytes() == b"cipher_status" {
        ffi::SQLITE_DENY
    } else {
        ffi::SQLITE_OK
    }
}

#[inline(never)]
unsafe extern "C" fn install_cipher_status_denial<P>(
    db: *mut ffi::sqlite3,
    _: *mut P,
    _: *const ffi::sqlite3_api_routines,
) -> c_int {
    let filename = ffi::sqlite3_db_filename(db, b"main\0".as_ptr().cast());
    if !filename.is_null()
        && CStr::from_ptr(filename)
            .to_bytes()
            .windows(K334_MARKER.len())
            .any(|window| window == K334_MARKER)
    {
        ffi::sqlite3_set_authorizer(db, Some(deny_cipher_status_pragma), std::ptr::null_mut())
    } else {
        ffi::SQLITE_OK
    }
}

/// Holds the V10 auto extension registered. Dropping it cancels the extension, so a panic in
/// the test cannot leave it registered for the rest of the process.
struct CipherStatusDenial;

impl CipherStatusDenial {
    /// Registers the extension. Connections opened from here on, and only those whose main
    /// filename carries the marker, have the `cipher_status` pragma denied.
    fn install() -> CipherStatusDenial {
        live_initialisation_first();
        assert_initialisation_recorded();
        let rc = unsafe { ffi::sqlite3_auto_extension(Some(install_cipher_status_denial)) };
        assert_eq!(rc, ffi::SQLITE_OK, "register the V10 auto extension");
        CipherStatusDenial
    }
}

impl Drop for CipherStatusDenial {
    fn drop(&mut self) {
        unsafe {
            ffi::sqlite3_cancel_auto_extension(Some(install_cipher_status_denial));
        }
    }
}

/// V9: with the `key` pragma denied by an authorizer, `open_raw` with a valid key returns
/// `Sqlite { step: "keying", detail }`. The detail carries SQLite's message and the result
/// codes of a denied statement, `rc=23 extended=23` (SQLITE_AUTH), and carries neither the
/// key hex in lower case nor in upper case, nor the SQL. No page is written under the
/// unkeyed connection: the path is absent or zero bytes, with no sibling.
#[test]
fn a_denied_key_pragma_throws_keying_with_result_codes_and_no_key_text() {
    let _serial = K334_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let scratch = Scratch::new("v9");
    let path = scratch
        .path()
        .join(format!("k334-deny-key-{}.sqlite", std::process::id()));
    // 0xAB has letters in its hex, so the lower and upper case spellings differ.
    let key = [0xABu8; 32];
    let hex_lower = key_hex(&key).to_lowercase();
    let hex_upper = key_hex(&key).to_uppercase();
    assert_ne!(hex_lower, hex_upper, "the key hex must differ by case for this check to mean something");

    let result = {
        let _denial = KeyPragmaDenial::install();
        open_raw(&path, Some(&key))
    };

    let mut failures: Vec<String> = Vec::new();
    match result {
        Ok(_) => failures.push("open_raw returned a connection although the key pragma was denied".to_string()),
        Err(MigrationError::Sqlite { step, detail }) => {
            if step != "keying" {
                failures.push(format!("step: expected \"keying\", got {step:?}"));
            }
            for needle in ["not authorized", "rc=23", "extended=23"] {
                if !detail.contains(needle) {
                    failures.push(format!("detail lacks {needle:?}: {detail:?}"));
                }
            }
            if !detail.ends_with("; rc=23 extended=23") {
                failures.push(format!("detail does not end with \"; rc=23 extended=23\": {detail:?}"));
            }
            for (label, leaked) in [("lower case key hex", &hex_lower), ("upper case key hex", &hex_upper)] {
                if detail.contains(leaked.as_str()) {
                    failures.push(format!("{label} in detail {detail:?}"));
                }
            }
            if detail.contains("PRAGMA") {
                failures.push(format!("the SQL is in detail {detail:?}"));
            }
        }
        Err(other) => failures.push(format!("expected a Sqlite keying error, got {other:?}")),
    }
    failures.extend(nothing_written(&path));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V10: with the `cipher_status` pragma denied and `key` allowed, `open_raw` with a valid key
/// returns `Sqlite { step: "cipher status", detail }`, because the status query itself fails and
/// nothing is decided from it. The detail carries SQLite's message and the result codes of a
/// denied statement, `rc=23 extended=23` (SQLITE_AUTH), and carries neither the key hex in
/// either letter case nor the SQL. No page is written: the path is absent or zero bytes, with
/// no sibling.
#[test]
fn a_denied_cipher_status_pragma_throws_cipher_status_with_result_codes_and_no_key_text() {
    let _serial = K334_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let scratch = Scratch::new("v10");
    let path = scratch
        .path()
        .join(format!("k334-deny-key-{}.sqlite", std::process::id()));
    // 0xAB has letters in its hex, so the lower and upper case spellings differ.
    let key = [0xABu8; 32];
    let hex_lower = key_hex(&key).to_lowercase();
    let hex_upper = key_hex(&key).to_uppercase();
    assert_ne!(hex_lower, hex_upper, "the key hex must differ by case for this check to mean something");

    let result = {
        let _denial = CipherStatusDenial::install();
        open_raw(&path, Some(&key))
    };

    let mut failures: Vec<String> = Vec::new();
    match result {
        Ok(_) => failures.push("open_raw returned a connection although the cipher_status pragma was denied".to_string()),
        Err(MigrationError::Sqlite { step, detail }) => {
            if step != "cipher status" {
                failures.push(format!("step: expected \"cipher status\", got {step:?}"));
            }
            if !detail.contains("rc=23 extended=23") {
                failures.push(format!("detail lacks \"rc=23 extended=23\": {detail:?}"));
            }
            for (label, leaked) in [("lower case key hex", &hex_lower), ("upper case key hex", &hex_upper)] {
                if detail.contains(leaked.as_str()) {
                    failures.push(format!("{label} in detail {detail:?}"));
                }
            }
            if detail.contains("PRAGMA") {
                failures.push(format!("the SQL is in detail {detail:?}"));
            }
        }
        Err(other) => failures.push(format!("expected a Sqlite cipher status error, got {other:?}")),
    }
    failures.extend(nothing_written(&path));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
