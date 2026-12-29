//! The close step of every staged temp: close(2) with its result observed.

/// Close `file` and report what close(2) returned, where dropping a `File`
/// discards it. close(2) can report a write error the kernel deferred (EIO from
/// an NFS or FUSE server, for one), and every write path treats that as a
/// failed write so it agrees with the Swift port, whose `fillTemp` returns the
/// close errno. On unix the descriptor is taken from the `File` with
/// `into_raw_fd`, so it is closed exactly once, here, and `close` is declared
/// locally because the crate takes no `libc` dependency. Off unix the `File` is
/// dropped and `Ok` returned: there is no close result to observe there.
///
/// Its one production caller is `stage_temp`, the staging of all three written
/// temps: the key-file create (`create_key_file_with`), the backup record
/// (`write_backup_record_file_seamed`) and the repair
/// (`repair_install_key_seamed`). close(2) on a local file in a temp directory
/// does not fail, so the tests
/// replace only the close step: they stage through `stage_temp_with` with a
/// close that runs `close_observed` and then reports EIO, as a close that
/// reported a deferred write error would. The write, the fsync and the
/// close-result handling are the production ones. C1
/// (`staging_close_error_is_reported`)
/// does that for the backup record, C2
/// (`repair_staging_close_error_keeps_key_file`) for the repair
/// and K3b (`create_staging_close_error_leaves_no_key_and_no_temp`) for the
/// key-file create; C3 (`fill_temp_first_error_wins`)
/// pins that the first error wins.
pub fn close_observed(file: std::fs::File) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::io::IntoRawFd as _;
        extern "C" {
            fn close(fd: i32) -> i32;
        }
        let fd = file.into_raw_fd();
        // SAFETY: `fd` was owned by `file`, which `into_raw_fd` consumed, so nothing
        // else closes it; it is closed once here and not used afterwards. There is
        // no retry on EINTR: Linux releases the descriptor even then and POSIX
        // leaves its state unspecified, so a retry could close a descriptor
        // another thread has just been given. Swift's `fillTemp` does not retry
        // either.
        if unsafe { close(fd) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        drop(file);
        Ok(())
    }
}
