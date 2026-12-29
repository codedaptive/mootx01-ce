use std::path::Path;

pub(super) fn add_page_reserve(path: &str, reserve: i32) {
    let source = persistence_kit::sqlite_open_v2(Path::new(path), rusqlite::OpenFlags::default())
        .expect("SQLite initializes for the source estate")
        .expect("the source estate opens");
    source.execute_batch("PRAGMA journal_mode=DELETE;")
        .expect("the source estate leaves WAL mode");
    drop(source);

    let sibling = format!("{path}.reserve-{reserve}.sqlite");
    let conn = persistence_kit::sqlite_open_v2(Path::new(&sibling), rusqlite::OpenFlags::default())
        .expect("SQLite initializes for the reserve fixture")
        .expect("the reserve fixture opens");
    let mut reserve_copy = reserve;
    let rc = unsafe {
        rusqlite::ffi::sqlite3_file_control(
            conn.handle(),
            std::ptr::null(),
            38,
            &mut reserve_copy as *mut i32 as *mut std::ffi::c_void,
        )
    };
    assert_eq!(rc, rusqlite::ffi::SQLITE_OK, "SQLITE_FCNTL_RESERVE_BYTES must be accepted");
    conn.execute_batch(&format!("ATTACH '{}' AS source KEY '';", path.replace('\'', "''")))
        .expect("the plaintext source estate attaches");
    conn.query_row("SELECT sqlcipher_export('main', 'source');", [], |_| Ok(()))
        .expect("the source estate exports into the reserve fixture");
    for field in ["user_version", "application_id"] {
        let value: i32 = conn.query_row(&format!("PRAGMA source.{field};"), [], |row| row.get(0))
            .expect("the source estate header field reads");
        conn.execute_batch(&format!("PRAGMA main.{field} = {value};"))
            .expect("the reserve fixture header field writes");
    }
    conn.execute_batch("DETACH source;").expect("the source estate detaches");
    conn.execute_batch("PRAGMA journal_mode=WAL;")
        .expect("the reserve fixture enters WAL mode");
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .expect("the reserve fixture checkpoints into the main file");
    drop(conn);
    std::fs::rename(&sibling, path).expect("the reserve fixture replaces the source estate");
    assert_eq!(std::fs::read(path).expect("the reserve fixture reads")[20] as i32, reserve);
}
