// DrainLease: one stream's drain lease file and its owner token.

use std::path::PathBuf;

/// A stream-keyed heartbeat-TTL drain lease.
///
/// One instance per (estate directory, stream) pair. Two different streams
/// produce independent lease files and can both be held simultaneously.
///
/// Owner identity is the caller-supplied token (typically PID + Arc address
/// or similar per-process nonce), so a reused PID after a crash cannot
/// impersonate the prior holder.
pub struct DrainLease {
    /// Lease file: `<directory>/<stream>.drain.lease`.
    /// Each stream gets its own file, so leases are fully independent.
    pub(super) lease_path: PathBuf,
    /// Per-writer temp sibling for atomic replace (write tmp, then rename),
    /// unique by owner token so two concurrent writers never share a temp
    /// and clobber each other mid-rename.
    pub(super) tmp_path: PathBuf,
    /// Owner token: typically `"pid-<pid>-<instance_ptr>"`.
    pub(super) owner: String,
    /// The lease is fresh while its heartbeat is within this window (seconds).
    pub(super) ttl_secs: f64,
    /// The lease directory, walked by `sweep_stale_temps`.
    pub(super) dir: PathBuf,
    /// `.<stream>.drain.lease.tmp.`: every writer's temp for this stream
    /// starts with it, and the rest of the name is the writer's owner token.
    pub(super) tmp_prefix: String,
    /// `<stream>.drain.lease.sb-*`: the temp-name prefix Foundation's atomic
    /// file write uses. Neither port's DrainLease writes one; swept on acquire.
    pub(super) legacy_tmp_prefix: String,
}
