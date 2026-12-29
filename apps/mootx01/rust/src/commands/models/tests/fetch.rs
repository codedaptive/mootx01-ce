// codechi:test rit
//! commands/models/tests/fetch.rs — the archive cap, the counted copy, and the https and file fetch paths.

use model_runtime_kit::PinnedFile;

use super::support::temp;
use crate::commands::models::curl_https::http_status;
use crate::commands::models::system_fetch::fetch_through;
use crate::commands::models::{copy_capped, maximum_archive_bytes, FetchError};
use crate::core::release::CURL_TIMEOUTS;

#[test]
fn the_archive_cap_saturates_at_i64_max_as_in_swift() {
    let huge = PinnedFile { path: "a".into(), sha256: "0".repeat(64), bytes: i64::MAX };
    assert_eq!(maximum_archive_bytes(&[huge.clone(), huge.clone(), huge]), i64::MAX as u64);
    assert_eq!(maximum_archive_bytes(&[PinnedFile { path: "a".into(), sha256: "0".repeat(64), bytes: 3200 }]),
        3200 + 100 + 2048 + (1 << 20));
}

#[test]
fn a_counted_copy_refuses_past_its_cap_whatever_the_producer_states() {
    let mut out = Vec::new();
    assert_eq!(copy_capped(&mut std::io::Cursor::new(vec![7u8; 4096]), &mut out, 4096).unwrap(), 4096);
    assert_eq!(out.len(), 4096);
    let mut out = Vec::new();
    assert_eq!(copy_capped(&mut std::io::Cursor::new(vec![7u8; 4097]), &mut out, 4096).unwrap_err(),
        "the transfer passed its cap of 4096 bytes");
}

/// The https path through a stand-in curl that states no length and
/// writes past the cap: the counted copy stops it and removes the partial
/// file, and curl is started with `-q` first and the give-up bounds.
///
#[cfg(unix)]
#[test]
fn an_https_transfer_past_its_cap_stops_through_the_fetch() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp("fake-curl");
    let curl = dir.canonical.join("curl");
    let args = dir.canonical.join("args");
    std::fs::write(&curl, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nexec head -c 3000000 /dev/zero\n", args.display())).unwrap();
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
    let destination = dir.canonical.join("download.tar.gz");
    let reason = fetch_through(curl.as_os_str(), "https://example.test/x.tar.gz", &destination, 1_000_000).unwrap_err().reason;
    assert_eq!(reason, "the tarball could not be fetched: the transfer passed its cap of 1000000 bytes");
    assert!(!destination.exists());
    let args = std::fs::read_to_string(&args).unwrap();
    let args: Vec<&str> = args.lines().collect();
    assert_eq!(args.first(), Some(&"-q"));
    assert!(args.windows(CURL_TIMEOUTS.len()).any(|w| w == CURL_TIMEOUTS), "{args:?}");
}

/// The https path accepts exactly HTTP 200, as Swift's `CappedDownload`
/// does: a stand-in curl that exits 0 with another status (a 204, which
/// `-f` lets through) is refused and its file removed; a 200 keeps the
/// body. The status is read from curl's `--write-out` on stderr, and a
/// stated status travels on the refusal: a curl that exits 22 on a 404
/// (`-f`) carries `http_status` 404 (EE-MODEL-TAG-FAILURE).
///
#[cfg(unix)]
#[test]
fn only_an_http_200_answer_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp("fake-curl-status");
    // "none": a curl that exits 0 and states no status (one before 7.63, where `%{stderr}`
    // is not understood) is refused, never kept on trust.
    let refused = |reason: &str, http_status| -> Result<(), FetchError> { Err(FetchError { reason: reason.to_string(), http_status }) };
    for (status, expected) in [("204", refused("the tarball could not be fetched: the server answered 204", Some(204))),
                               ("none", refused("the tarball could not be fetched: the server answered nothing", None)),
                               ("404", refused("the tarball could not be fetched: curl: (22) The requested URL returned error: 404", Some(404))),
                               ("200", Ok(()))] {
        let curl = dir.canonical.join(format!("curl-{status}"));
        let line = if status == "none" { String::new() } else { format!("printf '\\nmoot-http-status {status}\\n' >&2\n") };
        // The 404 stand-in exits as curl -f does: status 22, its message on stderr.
        let exit = if status == "404" { "echo 'curl: (22) The requested URL returned error: 404' >&2\nexit 22\n" } else { "" };
        std::fs::write(&curl, format!("#!/bin/sh\nprintf body\n{line}{exit}")).unwrap();
        std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
        let destination = dir.canonical.join(format!("download-{status}.tar.gz"));
        assert_eq!(fetch_through(curl.as_os_str(), "https://example.test/x.tar.gz", &destination, 1_000), expected);
        assert_eq!(destination.exists(), status == "200");
    }
    assert_eq!(http_status("curl: (22) boom\nmoot-http-status 404\n"), ("curl: (22) boom".to_string(), Some("404".to_string())));
}

/// A local tarball is opened once without following a link and checked
/// on that handle: a FIFO is refused at once (never waited on), and a
/// file over the cap is refused.
#[cfg(unix)]
#[test]
fn a_file_tarball_is_checked_on_its_one_open() {
    let dir = temp("file-open");
    let fifo = dir.canonical.join("fifo.tar.gz");
    let path = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o644) }, 0);
    let destination = dir.canonical.join("copy.tar.gz");
    assert_eq!(fetch_through(std::ffi::OsStr::new("curl"), &format!("file://{}", fifo.display()), &destination, 10).unwrap_err(),
        FetchError::from(format!("the tarball {} is not a regular file", fifo.display())));
    let big = dir.canonical.join("big.tar.gz");
    std::fs::write(&big, vec![1u8; 11]).unwrap();
    assert_eq!(fetch_through(std::ffi::OsStr::new("curl"), &format!("file://{}", big.display()), &destination, 10).unwrap_err(),
        FetchError::from("the tarball is 11 bytes, more than its pinned files allow (10)".to_string()));
    std::fs::write(&big, vec![1u8; 10]).unwrap();
    fetch_through(std::ffi::OsStr::new("curl"), &format!("file://{}", big.display()), &destination, 10).unwrap();
    assert_eq!(std::fs::read(&destination).unwrap(), vec![1u8; 10]);
}
