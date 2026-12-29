//! `ResidentArrayStore`: removing the stale temp files of dead writers.

use super::*;

impl ResidentArrayStore {
    /// Attempt to remove the legacy fixed-name temp and recognised other-PID
    /// temps whose liveness probe returns false. Own-PID and unrecognised
    /// names stay. Called on every sidecar read and on a load with no sidecar.
    /// Directory and removal errors are ignored; later calls can retry.
    pub fn discard_stale_temp(path: &Path) {
        // Names compare as OS-encoded bytes, so a sidecar or temp name that
        // is not UTF-8 is still matched.
        let Some(sidecar_name) = path.file_name().map(|n| n.as_encoded_bytes()) else { return };
        // A bare file name has an empty parent; it lives in the current
        // directory, as Swift's `deletingLastPathComponent` resolves it.
        let dir = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        let Ok(entries) = fs::read_dir(dir) else { return };
        let own_pid = std::process::id();
        for entry in entries.flatten() {
            if Self::should_discard_temp(
                entry.file_name().as_encoded_bytes(),
                sidecar_name,
                own_pid,
                &process_is_alive,
            ) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    /// Whether `candidate`, a file name in the sidecar's directory, is a
    /// stale temp of the sidecar named `sidecar_name`. Reads no files.
    ///
    /// True for the legacy fixed name `<sidecar_name>.tmp`, and for
    /// `<sidecar_name>.<pid>.<token>.<seq>.tmp` whose pid is not `own_pid`
    /// and for which `process_is_alive` answers false. Anything else stays:
    /// a temp of this process may be mid-write, and a name that does not
    /// parse exactly is not ours to delete. `process_is_alive` is asked only
    /// about a parsed pid other than `own_pid`.
    ///
    /// Names are taken as bytes (`&str` or OS-encoded `&[u8]`), so a name
    /// that is not UTF-8 is still matched. The sidecar-name prefix compares
    /// byte for byte; the suffix after it must be UTF-8 to parse, and a name
    /// whose suffix is not stays.
    pub(crate) fn should_discard_temp<N: AsRef<[u8]> + ?Sized>(
        candidate: &N,
        sidecar_name: &N,
        own_pid: u32,
        process_is_alive: &dyn Fn(u32) -> bool,
    ) -> bool {
        let (candidate, sidecar_name) = (candidate.as_ref(), sidecar_name.as_ref());
        let Some(suffix) = candidate.strip_prefix(sidecar_name).and_then(|s| s.strip_prefix(b"."))
        else {
            return false;
        };
        if suffix == b"tmp" {
            // Deletes the legacy fixed-name temp exactly as pre-fix readers
            // do, so a pre-fix writer is exposed to it no more than to
            // another pre-fix reader.
            return true;
        }
        let Ok(suffix) = std::str::from_utf8(suffix) else { return false };
        match Self::temp_writer_pid(suffix) {
            Some(pid) if pid != own_pid => !process_is_alive(pid),
            _ => false,
        }
    }

    /// The writer pid of a temp-name suffix `<pid>.<token>.<seq>.tmp`, parsed
    /// strictly: pid ASCII digits in 1..=u32::MAX, token exactly 32 of
    /// `[0-9a-f]`, seq one or more ASCII digits, nothing after `.tmp`.
    fn temp_writer_pid(suffix: &str) -> Option<u32> {
        let mut parts = suffix.strip_suffix(".tmp")?.split('.');
        let (pid, token, seq) = (parts.next()?, parts.next()?, parts.next()?);
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        let well_formed = parts.next().is_none()
            && digits(pid)
            && digits(seq)
            && token.len() == 32
            && token.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if !well_formed {
            return None;
        }
        pid.parse::<u32>().ok().filter(|&pid| pid != 0)
    }
}
