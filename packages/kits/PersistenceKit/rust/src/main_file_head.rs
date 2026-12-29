//! Read the main database file's head through a SQLite connection's own VFS
//! file. Opening and closing a second descriptor would release every POSIX lock
//! this process holds on the file (S-257). Rusqlite exposes no safe call for the
//! VFS read, so it requires unsafe.

use rusqlite::Connection;

/// The main database file's length and, when it holds at least 16 bytes, its
/// first 16 bytes, read through the connection's OWN descriptor
/// (`SQLITE_FCNTL_FILE_POINTER`, then the VFS file's `xFileSize` and `xRead`).
/// No descriptor is opened or closed, so no POSIX lock this process holds on
/// the file is released. The read takes no lock and decodes nothing: it is the
/// raw header, as `detect_estate_file_state` reads it. `None` when the
/// connection has no open main file or the VFS call fails.
pub(crate) fn main_file_head(conn: &Connection) -> Option<(i64, [u8; 16])> {
    use rusqlite::ffi;
    let mut file: *mut ffi::sqlite3_file = std::ptr::null_mut();
    // SAFETY: `conn.handle()` is the live handle `conn` owns for this call.
    // `Connection` is `!Sync`, so while this thread holds `&Connection` no other
    // thread uses the handle through it, whatever threading mode the caller
    // opened it in, and the calls below run one at a time on this thread.
    // `SQLITE_FCNTL_FILE_POINTER` writes one `sqlite3_file*` into `file`; the
    // schema name is a NUL-terminated literal.
    let rc = unsafe {
        ffi::sqlite3_file_control(
            conn.handle(),
            b"main\0".as_ptr().cast(),
            ffi::SQLITE_FCNTL_FILE_POINTER,
            (&mut file as *mut *mut ffi::sqlite3_file).cast(),
        )
    };
    if rc != ffi::SQLITE_OK || file.is_null() {
        return None;
    }
    // SAFETY: `file` is the main database file SQLite opened for `conn` and
    // keeps open while `conn` lives. A null `pMethods` means it is not open.
    let methods = unsafe { (*file).pMethods };
    if methods.is_null() {
        return None;
    }
    // SAFETY: `methods` is the VFS method table of the open file.
    let (file_size, read) = unsafe { ((*methods).xFileSize?, (*methods).xRead?) };
    let mut size: ffi::sqlite3_int64 = 0;
    // SAFETY: `file` is open; `size` is a valid out-pointer.
    if unsafe { file_size(file, &mut size) } != ffi::SQLITE_OK {
        return None;
    }
    let mut head = [0u8; 16];
    if size >= head.len() as i64 {
        // SAFETY: `file` is open; `head` is a writable 16-byte buffer.
        let rc = unsafe { read(file, head.as_mut_ptr().cast(), head.len() as std::os::raw::c_int, 0) };
        if rc != ffi::SQLITE_OK {
            return None;
        }
    }
    Some((size, head))
}
