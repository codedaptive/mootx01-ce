// codechi:test zut
use crate::primary_open_error::primary_open_error;
use rusqlite::ffi;

#[test]
fn primary_open_error_keeps_the_primary_code_and_the_message() {
    let rows: [(&str, i32, Option<&str>, i32, ffi::ErrorCode); 3] = [
        (
            "cantopen_isdir",
            ffi::SQLITE_CANTOPEN_ISDIR,
            Some("unable to open"),
            14,
            ffi::ErrorCode::CannotOpen,
        ),
        ("cantopen", 14, None, 14, ffi::ErrorCode::CannotOpen),
        (
            "ioerr_read",
            ffi::SQLITE_IOERR_READ,
            Some("disk"),
            10,
            ffi::ErrorCode::SystemIoFailure,
        ),
    ];
    for (label, input, message, expected, expected_code) in rows {
        let error = rusqlite::Error::SqliteFailure(
            ffi::Error::new(input),
            message.map(str::to_owned),
        );
        match primary_open_error(error) {
            rusqlite::Error::SqliteFailure(code, got) => {
                assert_eq!(i32::from(code.extended_code), expected, "{label}");
                assert_eq!(code.code, expected_code, "{label}");
                assert_eq!(got.as_deref(), message, "{label}");
            }
            other => panic!("{label}: expected SqliteFailure, got {other:?}"),
        }
    }
    assert!(matches!(
        primary_open_error(rusqlite::Error::InvalidQuery),
        rusqlite::Error::InvalidQuery
    ));
}
