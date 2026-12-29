pub(crate) fn primary_open_error(error: rusqlite::Error) -> rusqlite::Error {
    match error {
        rusqlite::Error::SqliteFailure(code, message) => rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(i32::from(code.extended_code) & 0xff),
            message,
        ),
        other => other,
    }
}
