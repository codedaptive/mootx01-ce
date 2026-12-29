// codechi:test zut
use super::*;

#[test]
fn unsafe_member_reason_rejects_absolute_and_traversal() {
    // Absolute paths must be rejected regardless of OS separator conventions.
    assert!(unsafe_member_reason("/etc/passwd").is_some());
    assert!(unsafe_member_reason("/absolute/path/file.bin").is_some());
    // Directory traversal (`..` component anywhere in the path) must be rejected.
    assert!(unsafe_member_reason("../etc/passwd").is_some());
    assert!(unsafe_member_reason("subdir/../../etc/passwd").is_some());
    assert!(unsafe_member_reason("a/b/../../../evil").is_some());
    // Normal relative paths must be accepted.
    assert!(unsafe_member_reason("mootx01").is_none());
    assert!(unsafe_member_reason("moot-mgr").is_none());
    assert!(unsafe_member_reason("data/subdir/file.txt").is_none());
    // A file named literally `..something` (starts with `..` but is not the
    // parent-dir component) must be accepted — it is not a traversal.
    assert!(unsafe_member_reason("..dotfile").is_none());
}

#[test]
fn unsafe_member_reason_rejects_windows_absolute_path_forms() {
    // Windows drive-letter absolute path with backslash (C:\path).
    assert!(unsafe_member_reason("C:\\evil").is_some(), "C:\\evil must be rejected");
    // Windows drive-letter absolute path with forward slash (C:/path).
    assert!(unsafe_member_reason("C:/evil").is_some(), "C:/evil must be rejected");
    // Windows drive-relative path without separator (C:relative) —
    // still unsafe: resolves relative to the current directory of drive C.
    assert!(unsafe_member_reason("C:relative").is_some(), "C:relative must be rejected");
    // Windows leading backslash — rooted to current drive (\path).
    assert!(unsafe_member_reason("\\evil").is_some(), r"\evil must be rejected");
    // Windows UNC path (\\server\share\...) — leading \\ caught by leading \.
    assert!(unsafe_member_reason("\\\\srv\\share\\evil").is_some(), r"\\srv\share must be rejected");
    // Windows-style .. traversal with backslash separator — must be caught even
    // on macOS/Linux where Path::components() uses / as the only separator.
    assert!(unsafe_member_reason("..\\..\\evil").is_some(), r"..\..\ traversal must be rejected");
    assert!(unsafe_member_reason("a\\..\\..\\evil").is_some(), r"a\..\..\ traversal must be rejected");
    // Normal relative paths are still accepted.
    assert!(unsafe_member_reason("dir/file.txt").is_none(), "safe relative path must be accepted");
    assert!(unsafe_member_reason("..dotfile").is_none(), "..dotfile is not a traversal component");
}
