pub(super) fn raw(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap()
}
