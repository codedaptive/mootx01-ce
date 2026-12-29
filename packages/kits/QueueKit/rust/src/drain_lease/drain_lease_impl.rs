// impl DrainLease: kept whole, one inherent impl block (acquire, heartbeat, release, lease file I/O) over the lease's private state (S-535).

use std::path::Path;

use super::{holder_is_alive, DrainLease, DRAIN_LEASE_TTL_SECS};

impl DrainLease {
    /// Create a new `DrainLease` for a specific stream within an estate directory.
    ///
    /// # Parameters
    /// - `dir`: The durable maildir directory for this queue (beside the estate db).
    /// - `stream`: The stream key (e.g. `"encode"`, `"dreaming"`). Used as the
    ///   lease filename prefix so different streams have independent leases.
    ///   This constructor does not check it against
    ///   [`crate::MAX_STREAM_ID_UTF8_BYTES`]. The temp name fails only once the
    ///   sanitised stream plus the owner token passes NAME_MAX; the write
    ///   then fails and `try_acquire` returns false.
    ///   `QueueCheckpointStore::acquire_drain_lease` refuses such a stream with
    ///   `InvalidIdentifier` before it builds a lease.
    /// - `owner`: A per-process identifier that uniquely identifies this drainer
    ///   instance. Recommended form: `format!("pid-{}-{:p}", std::process::id(), arc_ptr)`.
    /// The TTL is [`DRAIN_LEASE_TTL_SECS`] (15 s); `with_ttl` overrides it.
    pub fn new(dir: &Path, stream: &str, owner: String) -> Self {
        Self::with_ttl(dir, stream, owner, DRAIN_LEASE_TTL_SECS)
    }

    /// Create a `DrainLease` with an explicit TTL (primarily for tests with short TTLs).
    pub fn with_ttl(dir: &Path, stream: &str, owner: String, ttl_secs: f64) -> Self {
        // Sanitise the stream key so the filename is safe on all platforms.
        let safe_stream: String = stream
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        // Sanitise the owner token for use in the temp filename (no slashes, spaces).
        let safe_owner: String = owner
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        let lease_path = dir.join(format!("{safe_stream}.drain.lease"));
        let tmp_prefix = format!(".{safe_stream}.drain.lease.tmp.");
        let tmp_path = dir.join(format!("{tmp_prefix}{safe_owner}"));
        let legacy_tmp_prefix = format!("{safe_stream}.drain.lease.sb-");
        Self { lease_path, tmp_path, owner, ttl_secs, dir: dir.to_path_buf(), tmp_prefix, legacy_tmp_prefix }
    }

    // MARK: - Public API

    /// Acquire the lease iff it is absent, expired, or its holder is dead.
    /// Returns `true` iff this drainer holds the lease after the call.
    ///
    /// If another drainer holds a fresh (non-expired) lease, returns `false`
    /// and the caller should stand down. `now_secs` is wall-clock epoch seconds
    /// (infrastructure — pass `wall_now_secs()`).
    pub fn try_acquire(&self, now_secs: f64) -> bool {
        self.sweep_stale_temps();
        if let Some((held_owner, held_at)) = self.read() {
            if held_owner != self.owner && now_secs - held_at <= self.ttl_secs && holder_is_alive(&held_owner) {
                return false; // fresh and held by another live drainer — stand down
            }
        }
        // Absent, ours, or stale → (re)claim, then re-read to resolve a write
        // race: atomic rename is last-writer-win; the losing writer sees the
        // winner's token on re-read and defers.
        self.write(now_secs);
        self.read().map(|(o, _)| o == self.owner).unwrap_or(false)
    }

    /// Refresh the heartbeat while this drainer actively holds the lease.
    ///
    /// Call at [`DRAIN_LEASE_HEARTBEAT_SECS`](super::DRAIN_LEASE_HEARTBEAT_SECS) cadence (every ~5 s) while
    /// draining to prevent the lease expiring during a slow drain pass. Does
    /// not check ownership — the caller is responsible for only heartbeating
    /// when it successfully acquired.
    pub fn heartbeat(&self, now_secs: f64) {
        self.write(now_secs);
    }

    /// Whether another drainer currently holds a fresh (non-expired) lease.
    ///
    /// Returns `true` iff the lease file exists, its heartbeat is within the
    /// TTL, its owner is not this drainer, and the owner process is alive.
    pub fn is_held_by_other(&self, now_secs: f64) -> bool {
        match self.read() {
            Some((owner, at)) => owner != self.owner && now_secs - at <= self.ttl_secs && holder_is_alive(&owner),
            None => false,
        }
    }

    /// Release the lease on clean teardown. Removes the lease file so another
    /// drainer can take over immediately rather than waiting out the TTL.
    /// Only removes the file if this drainer still holds it.
    pub fn release(&self) {
        if self.read().map(|(o, _)| o == self.owner).unwrap_or(false) {
            let _ = std::fs::remove_file(&self.lease_path);
        }
        let _ = std::fs::remove_file(&self.tmp_path);
    }

    /// Remove the temp files that writers which no longer exist left beside
    /// the lease. A writer killed between writing its temp and renaming it
    /// leaves `.<stream>.drain.lease.tmp.<owner>` behind, and any
    /// `<stream>.drain.lease.sb-*` temp (Foundation's atomic-write temp name)
    /// is swept too. Neither is ever read:
    /// a completed write renames its temp away, so a temp whose owner is dead
    /// is garbage. Runs on every acquire. Temps of live owners (another
    /// drainer mid-write) are left alone.
    fn sweep_stale_temps(&self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let dead_owner_temp = name.strip_prefix(&self.tmp_prefix)
                .map(|owner| owner != self.owner && !holder_is_alive(owner))
                .unwrap_or(false);
            if dead_owner_temp || name.starts_with(&self.legacy_tmp_prefix) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    // MARK: - File I/O — format: `<owner>\n<epochSeconds>`

    fn read(&self) -> Option<(String, f64)> {
        let text = std::fs::read_to_string(&self.lease_path).ok()?;
        let mut lines = text.splitn(2, '\n');
        let owner = lines.next()?.to_string();
        let at: f64 = lines.next()?.trim().parse().ok()?;
        Some((owner, at))
    }

    fn write(&self, now_secs: f64) {
        let body = format!("{}\n{}", self.owner, now_secs);
        // Atomic replace: write a per-writer temp then rename so a concurrent
        // reader never sees a torn file. Per-owner tmp path prevents two
        // concurrent writers from clobbering each other's temp mid-rename.
        //
        // On Windows a rename can fail while the destination is held open (e.g.
        // ERROR_ACCESS_DENIED); POSIX replaces the destination atomically. The
        // fallback removes the stale destination and retries. That is not fully
        // atomic on Windows (a window between remove and rename) but is the
        // idiomatic cross-platform approximation: the same window exists in
        // every Windows file-copy utility. On POSIX the first rename replaces
        // the destination, so the fallback runs only when that rename fails.
        if std::fs::write(&self.tmp_path, body.as_bytes()).is_ok() {
            if std::fs::rename(&self.tmp_path, &self.lease_path).is_err() {
                let _ = std::fs::remove_file(&self.lease_path);
                if std::fs::rename(&self.tmp_path, &self.lease_path).is_err() {
                    // A temp that could not become the lease is garbage.
                    let _ = std::fs::remove_file(&self.tmp_path);
                }
            }
        }
    }
}
