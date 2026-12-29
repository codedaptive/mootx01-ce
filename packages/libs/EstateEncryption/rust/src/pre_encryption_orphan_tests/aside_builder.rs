// codechi:test zut
//! B1 to B15: the guard-only builder `pre_encryption_aside`, compared byte for byte.

use crate::*;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The builder's answer for `input` as the exact bytes of the aside, or `None` when
/// the builder has no aside. The B vectors compare bytes, not `Path` values: `Path`
/// equality ignores a trailing separator and a `.` component, and those are the very
/// differences B2 to B5 pin.
fn aside_for(input: &str) -> Option<OsString> {
    pre_encryption_aside(Path::new(input)).map(PathBuf::into_os_string)
}

/// B1. A plain absolute name gets the suffix appended to its file name.
#[cfg(unix)]
#[test]
fn aside_builder_plain_name() {
    assert_eq!(
        aside_for("/d/estate.sqlite"),
        Some(OsString::from("/d/estate.sqlite.pre-encryption"))
    );
}

/// B2. A trailing separator is not a component. The aside names the file, not an empty
/// name after the separator.
#[cfg(unix)]
#[test]
fn aside_builder_trailing_separator() {
    assert_eq!(
        aside_for("/d/estate.sqlite/"),
        Some(OsString::from("/d/estate.sqlite.pre-encryption"))
    );
}

/// B3. A trailing `.` component is dropped.
#[cfg(unix)]
#[test]
fn aside_builder_trailing_dot() {
    assert_eq!(
        aside_for("/d/estate.sqlite/."),
        Some(OsString::from("/d/estate.sqlite.pre-encryption"))
    );
}

/// B4. A doubled separator leaves an empty component, which is dropped.
#[cfg(unix)]
#[test]
fn aside_builder_double_separator() {
    assert_eq!(
        aside_for("/d//estate.sqlite"),
        Some(OsString::from("/d/estate.sqlite.pre-encryption"))
    );
}

/// B5. An interior `.` component is dropped.
#[cfg(unix)]
#[test]
fn aside_builder_interior_dot() {
    assert_eq!(
        aside_for("/d/./estate.sqlite"),
        Some(OsString::from("/d/estate.sqlite.pre-encryption"))
    );
}

/// B6. An interior `..` is kept as written. The kernel resolves it at the probe, so the
/// aside stays in the directory the path names, not in one the text reduces to.
#[cfg(unix)]
#[test]
fn aside_builder_keeps_interior_dotdot() {
    assert_eq!(
        aside_for("/d/sub/../estate.sqlite"),
        Some(OsString::from("/d/sub/../estate.sqlite.pre-encryption"))
    );
}

/// B7. A trailing `..` names a directory, not a file, so there is no aside.
#[cfg(unix)]
#[test]
fn aside_builder_trailing_dotdot_has_no_aside() {
    assert_eq!(aside_for("/d/estate.sqlite/.."), None);
}

/// B8. `/d/..` ends in `..`, so it has no aside.
#[cfg(unix)]
#[test]
fn aside_builder_parent_of_directory_has_no_aside() {
    assert_eq!(aside_for("/d/.."), None);
}

/// B9. The root has no file name, so there is no aside.
#[cfg(unix)]
#[test]
fn aside_builder_root_has_no_aside() {
    assert_eq!(aside_for("/"), None);
}

/// B10. The empty path names nothing, so there is no aside.
#[test]
fn aside_builder_empty_path_has_no_aside() {
    assert_eq!(aside_for(""), None);
}

/// B11. A relative path is joined to the current directory first, so the aside is
/// absolute. The test reads the current directory and never changes it, because the
/// tests run in parallel.
#[cfg(unix)]
#[test]
fn aside_builder_relative_joins_current_dir() {
    let cwd = std::env::current_dir().expect("the test process has a current directory");
    assert_eq!(
        aside_for("a/estate.sqlite"),
        Some(cwd.join("a/estate.sqlite.pre-encryption").into_os_string())
    );
}

/// B12 (unix). A name whose bytes are not UTF-8 keeps those bytes exactly. The builder
/// works on `OsStr` and never converts through `str`, so the `\xff` byte reaches the
/// aside unchanged. The comparison is on the raw bytes. APFS does not allow a non-UTF-8
/// file name, so the Swift port has no vector for this case.
#[cfg(unix)]
#[test]
fn aside_builder_non_utf8_bytes_exact() {
    use std::os::unix::ffi::OsStrExt;
    let input = std::ffi::OsStr::from_bytes(b"/d/est\xffate");
    let aside =
        pre_encryption_aside(Path::new(input)).expect("a non-UTF-8 file name still has an aside");
    assert_eq!(
        aside.as_os_str().as_bytes(),
        &b"/d/est\xffate.pre-encryption"[..]
    );
}

/// B13. A relative path with a leading `.` component joins the current directory like B11,
/// and the `.` is dropped, as B5 drops an interior one.
#[test]
fn aside_builder_relative_leading_dot() {
    let cwd = std::env::current_dir().expect("the test process has a current directory");
    assert_eq!(
        aside_for("./x"),
        Some(cwd.join("x.pre-encryption").into_os_string())
    );
}

/// B14. A relative path with an interior `..` joins the current directory, and the `..` is
/// kept as written, as B6 keeps it for an absolute path.
#[cfg(unix)]
#[test]
fn aside_builder_relative_keeps_interior_dotdot() {
    let cwd = std::env::current_dir().expect("the test process has a current directory");
    assert_eq!(
        aside_for("a/../x"),
        Some(cwd.join("a/../x.pre-encryption").into_os_string())
    );
}

/// B15. A relative path ending in `..` names a directory, so it has no aside, as B7 has
/// none for an absolute path.
#[test]
fn aside_builder_relative_trailing_dotdot_has_no_aside() {
    assert_eq!(aside_for("x/.."), None);
}
