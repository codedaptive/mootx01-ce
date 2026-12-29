use std::path::{Path, PathBuf};

/// The package member a case names, inside the unpacked copy, or `None`. A
/// path that is absolute or climbs out, and a member that is not a regular file
/// (its own type, links not followed, so a link in the archive cannot lead out
/// of the copy) or does not resolve under the copy, are refused, never followed.
pub fn package_member(member: &str, unpacked: &Path) -> Option<PathBuf> {
    if member.starts_with('/') || member.split('/').any(|part| part == "..") { return None; }
    let file = unpacked.join(member);
    let regular = std::fs::symlink_metadata(&file).map(|m| m.file_type().is_file()).unwrap_or(false);
    let inside = file.canonicalize().ok().zip(unpacked.canonicalize().ok()).is_some_and(|(f, u)| f.starts_with(u));
    (regular && inside).then_some(file)
}
