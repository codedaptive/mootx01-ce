// codechi:test zut
//! F1 to F6: the pure checks, the SQLite floor and the cipher decision.

use crate::*;

// ─────────────────────────────────────────────────────────────────────────────
// The pure checks: the SQLite floor and the cipher decision (F1 to F3, F5 to F6)
// ─────────────────────────────────────────────────────────────────────────────

/// The F3 linked version: a below-floor input, SQLite 3.39.4. It is a test vector shared with
/// the Swift port, not the version either port links.
const F3_LINKED: i32 = 3_039_004;

const F3_FLOOR: i32 = 3_053_001;

/// The F3 message, verbatim. Both ports write this text for this input.
const F3_MESSAGE: &str = "the linked SQLite is 3.39.4 (3039004), below 3.53.1 (3053001), the lowest version this build supports; nothing was read or written";

/// The F6 message, verbatim. Both ports write this text.
const F6_MESSAGE: &str = "the linked SQLite has no cipher: PRAGMA cipher_version returned nothing, so an estate written now would be plaintext; nothing was read or written";

/// F1: a linked version equal to the floor passes. Equal is a supported version.
#[test]
fn f01_equal_version_passes() {
    assert_eq!(check_sqlite_version(SQLITE_VERSION_FLOOR, SQLITE_VERSION_FLOOR), Ok(()));
}

/// F2: one below the floor is refused, and the error carries both numbers, so the caller can
/// print them.
#[test]
fn f02_one_below_floor_is_refused_with_both_numbers() {
    assert_eq!(
        check_sqlite_version(SQLITE_VERSION_FLOOR - 1, SQLITE_VERSION_FLOOR),
        Err(MigrationError::SqliteVersionBelowFloor {
            linked: SQLITE_VERSION_FLOOR - 1,
            floor: SQLITE_VERSION_FLOOR,
        }),
    );
}

/// F3: the below-floor message is pinned verbatim. The dotted form is `n / 1000000`, `(n / 1000)
/// % 1000` and `n % 1000`, in integer division, and the Swift port writes the same text.
#[test]
fn f03_below_floor_message_is_pinned_verbatim() {
    let err = check_sqlite_version(F3_LINKED, F3_FLOOR).expect_err("3039004 is below 3053001");
    assert_eq!(err.to_string(), F3_MESSAGE);
}

#[test]
fn f04_floor_is_3_54_1_and_the_linked_version_equals_it() {
    assert_eq!(SQLITE_VERSION_FLOOR, 3_054_001);
    assert_eq!(
        rusqlite::version_number(),
        SQLITE_VERSION_FLOOR,
        "the linked SQLite must equal the floor"
    );
}

/// F4: the live engine passes both checks with no override set.
#[test]
fn f04_live_engine_check_passes_with_no_override() {
    check_linked_engine().expect("the live engine must pass the floor and the cipher checks");
}

/// F5: an absent cipher version (nil) is refused.
#[test]
fn f05_absent_cipher_is_refused() {
    assert_eq!(check_cipher_linked(None), Err(MigrationError::CipherNotLinked));
}

/// F5: an empty cipher version is refused, as nil is.
#[test]
fn f05_empty_cipher_is_refused() {
    assert_eq!(check_cipher_linked(Some("")), Err(MigrationError::CipherNotLinked));
}

/// F5: a reported cipher version passes.
#[test]
fn f05_reported_cipher_version_passes() {
    assert_eq!(check_cipher_linked(Some("4.16.0 community")), Ok(()));
}

/// F5: the live `PRAGMA cipher_version` returns exactly one non-empty row. A build without a
/// cipher returns no row, and `PRAGMA key` on it would be a no-op that writes plaintext.
#[test]
fn f05_live_pragma_cipher_version_is_non_empty() {
    let conn = sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open the in-memory connection");
    let mut stmt = conn.prepare("PRAGMA cipher_version;").expect("prepare PRAGMA cipher_version");
    let rows: Vec<Option<String>> = stmt
        .query_map([], |row| row.get::<_, Option<String>>(0))
        .expect("query PRAGMA cipher_version")
        .collect::<Result<Vec<_>, _>>()
        .expect("read the PRAGMA cipher_version rows");
    assert_eq!(rows.len(), 1, "PRAGMA cipher_version must return one row on a cipher build");
    let version = rows[0].clone().unwrap_or_default();
    assert!(!version.is_empty(), "PRAGMA cipher_version returned an empty value");
}

/// F6: the cipher-not-linked message is pinned verbatim.
#[test]
fn f06_cipher_not_linked_message_is_pinned_verbatim() {
    let err = check_cipher_linked(None).expect_err("an absent cipher must be refused");
    assert_eq!(err.to_string(), F6_MESSAGE);
}
