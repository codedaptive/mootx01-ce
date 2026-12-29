//! Why an archive member is unsafe to extract.

/// Check whether `member_path` (a single line from `tar -tf`) is safe to
/// extract into a destination directory. Returns `Some(reason)` when the
/// member is unsafe (absolute/rooted path or `..` traversal), `None` when
/// safe.
///
/// Checks both Unix and Windows absolute-path forms explicitly at the string
/// level, because `Path::is_absolute()` on Linux/macOS returns `false` for
/// Windows-style paths (this validator runs on all platforms via `mootx01
/// upgrade`, and Windows bsdtar may use either separator convention):
///   - leading `/` — Unix absolute
///   - leading `\` — Windows rooted-to-current-drive
///   - leading `\\` — Windows UNC (\\server\share) — caught by leading `\`
///   - leading `[A-Za-z]:` — Windows drive-letter prefix (C:\, C:/, C:rel)
///
/// `..` traversal is detected by splitting on BOTH `/` and `\` so that
/// Windows-style `a\..\..` paths are caught on all platforms.
///
/// Separated from `validate_tarball_members` so the path-safety logic can
/// be unit-tested without requiring a real tar archive on disk.
pub fn unsafe_member_reason(member_path: &str) -> Option<String> {
    // Reject absolute or rooted paths. Check raw string forms explicitly:
    //   - leading / or \ catches Unix absolute and Windows rooted paths
    //     (including UNC \\server\share whose first char is \)
    //   - leading [A-Za-z]: catches all Windows drive-letter forms:
    //     C:\path, C:/path, C:relative (drive-relative, still unsafe)
    // Path::is_absolute() is also checked for robustness, though on
    // Linux/macOS it only fires for the leading-/ case covered above.
    let first = member_path.as_bytes().first().copied();
    let is_slash_rooted = matches!(first, Some(b'/') | Some(b'\\'));
    let is_drive_rooted = member_path.len() >= 2
        && member_path.as_bytes()[0].is_ascii_alphabetic()
        && member_path.as_bytes()[1] == b':';
    if is_slash_rooted || is_drive_rooted || std::path::Path::new(member_path).is_absolute() {
        return Some(format!("absolute/rooted path in archive member: {member_path:?}"));
    }
    // Reject any `..` component regardless of depth — `foo/../../etc/passwd`
    // is a traversal even though it does not start with `..`. Split on both
    // `/` and `\` so Windows-style `a\..\..` paths are caught on all
    // platforms (Path::components() uses platform-native separator only).
    if member_path.split(['/', '\\']).any(|seg| seg == "..") {
        return Some(format!("directory traversal component '..' in archive member: {member_path:?}"));
    }
    None
}

#[cfg(test)]
#[path = "unsafe_member_reason_tests.rs"]
mod tests;
