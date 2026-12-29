// names_are_case_insensitive: the per-directory case probe, and the case
// decision it rests on.

#[cfg(windows)]
use std::cell::RefCell;
#[cfg(any(unix, windows))]
use std::fs;
#[cfg(any(windows, test))]
use std::io;
use std::path::Path;

use super::file_identity::FileIdentity;
#[cfg(windows)]
use super::file_identity::windows_file_identity;

/// Whether names in `directory` itself are looked up case-insensitively, asked
/// of that directory rather than assumed from the platform or from another
/// directory: its listing (UTF-8 names; a non-UTF-8 name cannot be swapped)
/// and the identity of each spelling (`symlink_metadata`, links not followed)
/// go to `case_insensitivity`. An unreadable directory answers no. Only the
/// directory the absent tail would be created in is asked, never a parent: a
/// parent on the same device can follow another rule (Linux ext4 sets case
/// folding per directory). The same probe as Swift's
/// `namesAreCaseInsensitive(in:)`.
#[cfg(unix)]
pub(super) fn names_are_case_insensitive(directory: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(entries) = fs::read_dir(directory) else { return false };
    let listing: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    case_insensitivity(&listing, |name| {
        fs::symlink_metadata(directory.join(name))
            .ok()
            .map(|metadata| FileIdentity { device: metadata.dev(), inode: metadata.ino().into() })
    })
}

/// The Windows directory-local probe uses the same listing/identity decision
/// as Unix. Incomplete enumeration or unavailable identities give no evidence;
/// neither the platform nor a parent's case rule supplies a replacement.
#[cfg(windows)]
pub(super) fn names_are_case_insensitive(directory: &Path) -> bool {
    let Ok(entries) = fs::read_dir(directory) else { return false };
    let Ok(listing) = windows_case_probe_listing(entries.map(|entry| entry.map(|entry| entry.file_name()))) else {
        return false;
    };
    // Keep both handles open through the comparison to guard against ID reuse
    // between the original and swapped lookups.
    let handles = RefCell::new(Vec::new());
    case_insensitivity(&listing, |name| {
        let (identity, handle) = windows_file_identity(&directory.join(name))?;
        handles.borrow_mut().push(handle);
        Some(identity)
    })
}

/// Read every entry before using the listing: a missing entry could hide a
/// second hard-link spelling. A non-Unicode name cannot equal a swapped UTF-8
/// candidate and is omitted, never lossily converted into another name.
#[cfg(any(windows, test))]
pub(super) fn windows_case_probe_listing(entries: impl IntoIterator<Item = io::Result<std::ffi::OsString>>) -> io::Result<Vec<String>> {
    let names = entries.into_iter().collect::<io::Result<Vec<_>>>()?;
    Ok(names.into_iter().filter_map(|name| name.into_string().ok()).collect())
}

/// Without a supported identity API there is no reliable probe; the absent
/// tail compares exactly.
#[cfg(not(any(unix, windows)))]
pub(super) fn names_are_case_insensitive(_directory: &Path) -> bool {
    false
}

/// The case decision for one directory, from its complete `listing` and an
/// `identity` lookup of a name in it. The first listed name holding an ASCII
/// letter is swapped in the case of its ASCII letters. When the listing also
/// holds the swapped spelling, the directory keeps two entries that differ only
/// in case, so it is case-sensitive, even if the two are hard links to one
/// file. Otherwise the directory is case-insensitive exactly when the swapped
/// spelling, absent from the listing, still looks up the same file as the
/// listed one. A directory listing no such name gives no answer, and no answer
/// is no: the tail then compares exactly, which can miss a registered record (a
/// deleted estate in an empty folder) but never selects one for a different
/// directory. ASCII only, because a volume's folding of other scripts (`ß`,
/// `İ`) differs from Unicode lowercasing and would make the probe itself
/// unreliable.
#[cfg_attr(not(any(unix, windows)), allow(dead_code))]
pub(super) fn case_insensitivity(listing: &[String], identity: impl Fn(&str) -> Option<FileIdentity>) -> bool {
    let Some(name) = listing.iter().find(|name| name.bytes().any(|b| b.is_ascii_alphabetic())) else {
        return false;
    };
    let swapped: String = name
        .chars()
        .map(|c| if c.is_ascii_uppercase() { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() })
        .collect();
    if listing.contains(&swapped) {
        return false;
    }
    match (identity(name), identity(&swapped)) {
        (Some(original), Some(variant)) => original == variant,
        _ => false,
    }
}
