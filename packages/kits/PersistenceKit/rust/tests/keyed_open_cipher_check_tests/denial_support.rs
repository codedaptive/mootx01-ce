//! Setup: the SQLite authorizer that denies `PRAGMA cipher_status` per marker (unsafe: C-ABI auto-extension and authorizer callbacks).

use super::*;

/// A marker file name and its switch. A connection whose main file has the
/// basename `marker` gets the authorizer, which denies `PRAGMA cipher_status`
/// only while `on` is set.
pub(super) struct Denial {
    pub(super) marker: &'static str,
    pub(super) on: AtomicBool,
}

impl Denial {
    pub(super) fn set(&self, on: bool) {
        self.on.store(on, Ordering::SeqCst);
    }
}

/// One entry per marker file. V4's estate starts with the denial lifted so the
/// estate can be written; the test turns the denial on for the refused merge.
pub(super) static DENIALS: [Denial; 7] = [
    Denial { marker: "v1-open.sqlite", on: AtomicBool::new(true) },
    Denial { marker: "v2-shard.sqlite", on: AtomicBool::new(true) },
    Denial { marker: "v4-estate.sqlite", on: AtomicBool::new(false) },
    Denial { marker: "v6-plain.sqlite", on: AtomicBool::new(true) },
    Denial { marker: "v7-install.sqlite", on: AtomicBool::new(true) },
    Denial { marker: "v8-attach.sqlite", on: AtomicBool::new(true) },
    Denial { marker: "v9-query.sqlite", on: AtomicBool::new(true) },
];

/// The switch registered for `marker`.
pub(super) fn denial(marker: &str) -> &'static Denial {
    DENIALS
        .iter()
        .find(|d| d.marker == marker)
        .unwrap_or_else(|| panic!("no denial registered for {marker}"))
}

/// The bytes after the last `/` of a C path.
pub(super) fn basename(path: &[u8]) -> &[u8] {
    path.rsplit(|b| *b == b'/').next().unwrap_or(path)
}

pub(super) unsafe extern "C" fn deny_cipher_status(
    user: *mut c_void,
    action: c_int,
    name: *const c_char,
    _: *const c_char,
    _: *const c_char,
    _: *const c_char,
) -> c_int {
    let denial = &*user.cast::<Denial>();
    let is_check = action == ffi::SQLITE_PRAGMA
        && !name.is_null()
        && CStr::from_ptr(name).to_bytes() == b"cipher_status";
    if is_check && denial.on.load(Ordering::SeqCst) {
        ffi::SQLITE_DENY
    } else {
        ffi::SQLITE_OK
    }
}

pub(super) unsafe extern "C" fn install_cipher_status_denial(
    db: *mut ffi::sqlite3,
    _: *mut *mut c_char,
    _: *const ffi::sqlite3_api_routines,
) -> c_int {
    let file = ffi::sqlite3_db_filename(db, b"main\0".as_ptr().cast());
    if file.is_null() {
        return ffi::SQLITE_OK;
    }
    let name = basename(CStr::from_ptr(file).to_bytes());
    match DENIALS.iter().find(|d| d.marker.as_bytes() == name) {
        Some(denial) => {
            let user = (denial as *const Denial).cast_mut().cast::<c_void>();
            ffi::sqlite3_set_authorizer(db, Some(deny_cipher_status), user)
        }
        None => ffi::SQLITE_OK,
    }
}

/// Registers the auto-extension once per process and never cancels it. The
/// tests run in parallel, and a cancel from one test would strip another's
/// authorizer mid-open. Only this module's marker names are ever affected.
pub(super) fn install_denial_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // Record initialization before auto-extension registration can initialize SQLite implicitly.
        drop(persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed")
            .expect("open initialization probe"));
        let rc = unsafe { ffi::sqlite3_auto_extension(Some(install_cipher_status_denial)) };
        assert_eq!(rc, ffi::SQLITE_OK, "the denial auto-extension must register");
    });
}
