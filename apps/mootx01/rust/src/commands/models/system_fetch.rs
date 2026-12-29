//! commands/models/system_fetch.rs — the system fetch: curl pinned to https, or a capped copy for a
//! `file://` URL, with the helpers only it uses.

use std::path::Path;

use super::curl_https::curl_https;
use super::package_url::file_url_path;
use super::{copy_capped, FetchError};

/// Fetch through curl pinned to https, or by copy for a `file://` URL; a
/// tarball past `cap` bytes is refused. Either way the cap is counted on the
/// bytes moved (`copy_capped`); a stated or checked size is only an early
/// refusal.
pub fn system_fetch(url: &str, destination: &Path, cap: u64) -> Result<(), FetchError> {
    fetch_through(std::ffi::OsStr::new("curl"), url, destination, cap)
}

/// `system_fetch` with the curl program named, so a test can drive the https
/// path with a stand-in producer.
pub(super) fn fetch_through(curl: &std::ffi::OsStr, url: &str, destination: &Path, cap: u64) -> Result<(), FetchError> {
    if url.starts_with("file://") {
        Ok(copy_file_capped(&file_url_path(url)?, destination, cap)?)
    } else {
        curl_https(curl, url, Some(destination), cap).map(|_| ())
            .map_err(|error| FetchError { reason: format!("the tarball could not be fetched: {}", error.reason), ..error })
    }
}

/// Copy a local tarball through one open that does not follow a link
/// (`O_NOFOLLOW`; `O_NONBLOCK` so a FIFO cannot hold the open; on Windows
/// `FILE_FLAG_OPEN_REPARSE_POINT`), checking that handle's type and size and
/// counting the bytes copied against `cap`, so a file swapped or grown after
/// the check is never copied past it.
fn copy_file_capped(source: &Path, destination: &Path, cap: u64) -> Result<(), String> {
    let unreadable = || format!("the tarball {} could not be read", source.display());
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_OPEN_REPARSE_POINT (winbase.h): open a link itself, not its target.
        options.custom_flags(0x0020_0000);
    }
    let not_regular = || format!("the tarball {} is not a regular file", source.display());
    let mut file = match options.open(source) {
        Ok(file) => file,
        // A link refused by `O_NOFOLLOW` is ELOOP: it is not a regular file.
        #[cfg(unix)]
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => return Err(not_regular()),
        Err(_) => return Err(unreadable()),
    };
    let metadata = file.metadata().map_err(|_| unreadable())?;
    if !metadata.is_file() { return Err(not_regular()); }
    if metadata.len() > cap { return Err(format!("the tarball is {} bytes, more than its pinned files allow ({cap})", metadata.len())); }
    let copied = std::fs::File::create(destination).map_err(|e| format!("the download could not be written: {e}"))
        .and_then(|mut out| copy_capped(&mut file, &mut out, cap));
    if copied.is_err() { let _ = std::fs::remove_file(destination); }
    copied.map(|_| ())
}
