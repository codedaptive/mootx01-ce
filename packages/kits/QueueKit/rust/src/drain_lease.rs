// drain_lease.rs — stream-keyed heartbeat-TTL drain lease for QueueKit.
// Kept over 150 lines only for its inline test module, which reaches the
// module's private items through `super::*`; its items are in `src/drain_lease/`.
//
// A stream-keyed, heartbeat-TTL drain lease. Many processes can open the same
// durable estate and each can start its own drain worker for a given queue
// stream. The lease coordinates drainers for each (estate, stream) pair;
// different streams have separate leases, so encode and dreaming drainers
// can run concurrently without blocking each other.
//
// The lease file is keyed by stream: `<dir>/<stream>.drain.lease`, so streams
// are fully independent — both can be acquired at once.
//
// This is a heartbeat-TTL lease with a PID-liveness check: a fresh lease blocks
// another drainer only while `holder_is_alive` counts its owner as alive.
// Liveness uses `/proc/<pid>` on Linux and `kill(pid, 0)` through a local FFI
// declaration on other Unix targets. The direct FFI call requires unsafe Rust;
// it avoids a libc crate and a subprocess, so drain threads do not fork for it.
// On non-Unix targets every holder counts as alive. The holder refreshes a
// wall-clock heartbeat; a would-be drainer stands down while another owner's
// lease is fresh and the owner counts as alive. Otherwise it attempts takeover,
// including when the heartbeat is older than the TTL (15 seconds by default).
//
// The lease is a file in the directory the caller names (for a SQLite estate,
// the directory beside its queue database). QueueKit has no database-backed
// lease (row lock or advisory lock) for a Postgres estate.
//
// Wall-clock here is INFRASTRUCTURE (lease liveness), not the deterministic
// drain engine.

#[cfg(test)]
use std::path::{Path, PathBuf};

mod drain_lease_ttl_secs;
mod drain_lease_heartbeat_secs;
mod drain_lease;
mod drain_lease_impl;
mod wall_now_secs;
mod holder_is_alive;

pub use drain_lease::DrainLease;
pub use drain_lease_heartbeat_secs::DRAIN_LEASE_HEARTBEAT_SECS;
pub use drain_lease_ttl_secs::DRAIN_LEASE_TTL_SECS;
pub use holder_is_alive::holder_is_alive;
pub use wall_now_secs::wall_now_secs;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Create a temporary directory for one test, cleaned up on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let dir = std::env::temp_dir()
                .join(format!("drain_lease_test_{}", uuid_simple()));
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A deterministic per-process "UUID" for temp dirs: process id plus a counter.
    fn uuid_simple() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        format!("{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed))
    }

    // Deterministic time base — all tests offset from here, no real wall clock.
    const T0: f64 = 1_700_000_000.0;

    /// The current process is alive.
    #[test]
    fn holder_is_alive_for_the_current_process() {
        assert!(holder_is_alive(&format!("pid-{}-x", std::process::id())));
    }

    /// A reaped child process is dead.
    #[cfg(unix)]
    #[test]
    fn holder_is_alive_reports_an_exited_child_as_dead() {
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        assert!(!holder_is_alive(&format!("pid-{pid}-x")));
    }

    /// Process 1 counts as alive; this does not require an EPERM result.
    #[cfg(unix)]
    #[test]
    fn holder_is_alive_for_process_one() {
        assert!(holder_is_alive("pid-1-x"));
    }

    /// PIDs outside the signed PID range are treated as alive.
    #[test]
    fn holder_is_alive_for_pids_outside_the_signed_pid_range() {
        assert!(holder_is_alive("pid-2147483648-x"));
        assert!(holder_is_alive("pid-4294967295-x"));
    }

    /// Owners without a parseable PID are treated as alive.
    #[test]
    fn holder_is_alive_for_owners_without_a_parseable_pid() {
        assert!(holder_is_alive("opaque-token"));
        assert!(holder_is_alive("pid-abc-x"));
    }

    /// A dead holder's fresh lease is reclaimable at once; a live holder still blocks.
    #[test]
    fn a_fresh_lease_of_a_dead_process_is_reclaimable_at_once() {
        let dir = std::env::temp_dir().join(format!("drain-lease-dead-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        // A child that has already exited: its pid is gone.
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let dead_pid = child.id();
        child.wait().unwrap();
        let mine = DrainLease::new(&dir, "encode", format!("pid-{}-mine", std::process::id()));
        std::fs::write(dir.join("encode.drain.lease"), format!("pid-{dead_pid}-old\n{}\n", wall_now_secs())).unwrap();
        assert!(!mine.is_held_by_other(wall_now_secs()), "a dead holder's fresh lease is not held");
        assert!(mine.try_acquire(wall_now_secs()), "reclaimed without waiting out the TTL");
        // A live foreign holder (this process under another token) still blocks.
        let other = DrainLease::new(&dir, "encode", format!("pid-{}-other", std::process::id()));
        assert!(other.is_held_by_other(wall_now_secs()));
        assert!(!other.try_acquire(wall_now_secs()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A temp left by a writer that no longer exists, and a Foundation `sb-` temp,
    /// are removed on acquire; a live writer's temp stays.
    #[test]
    fn acquire_sweeps_the_temps_of_dead_writers() {
        let dir = TempDir::new();
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let dead_pid = child.id();
        child.wait().unwrap();
        let dead = dir.path().join(format!(".encode.drain.lease.tmp.pid-{dead_pid}-0x1"));
        let legacy = dir.path().join("encode.drain.lease.sb-483da476-xrUrn6");
        let live = dir.path().join(format!(".encode.drain.lease.tmp.pid-{}-other", std::process::id()));
        let other_stream = dir.path().join(format!(".dreaming.drain.lease.tmp.pid-{dead_pid}-0x1"));
        for p in [&dead, &legacy, &live, &other_stream] { fs::write(p, "x\n1").unwrap(); }
        let lease = DrainLease::new(dir.path(), "encode", format!("pid-{}-mine", std::process::id()));
        assert!(lease.try_acquire(T0));
        assert!(!dead.exists(), "dead writer's temp swept");
        assert!(!legacy.exists(), "Foundation temp swept");
        assert!(live.exists(), "live writer's temp kept");
        assert!(other_stream.exists(), "another stream's temp is not this lease's to sweep");
        lease.release();
        assert!(!lease.tmp_path.exists(), "release leaves no temp of its own");
        assert!(!lease.lease_path.exists());
    }

    #[test]
    fn acquire_on_free_lease() {
        let dir = TempDir::new();
        let lease = DrainLease::new(dir.path(), "encode", "owner-a".to_string());
        assert!(lease.try_acquire(T0));
    }

    /// While one drainer holds a fresh lease, a second owner cannot acquire.
    /// `is_held_by_other` returns true for the blocked drainer.
    #[test]
    fn second_owner_blocked_while_lease_held() {
        let dir = TempDir::new();
        let owner1 = DrainLease::new(dir.path(), "encode", "owner-1".to_string());
        let owner2 = DrainLease::new(dir.path(), "encode", "owner-2".to_string());

        assert!(owner1.try_acquire(T0));
        assert!(!owner2.try_acquire(T0));
        assert!(owner2.is_held_by_other(T0));
    }

    /// After the TTL elapses with no heartbeat, the lease is re-acquirable.
    #[test]
    fn expired_lease_is_reacquirable() {
        let dir = TempDir::new();
        let ttl = 0.1_f64;
        let owner1 = DrainLease::with_ttl(dir.path(), "encode", "owner-1".to_string(), ttl);
        let owner2 = DrainLease::with_ttl(dir.path(), "encode", "owner-2".to_string(), ttl);

        assert!(owner1.try_acquire(T0));

        // Advance past TTL.
        let expired = T0 + 1.0;
        assert!(owner2.try_acquire(expired));
        // Owner1 is no longer the holder.
        assert!(owner1.is_held_by_other(expired));
    }

    /// Heartbeat keeps the lease held across what would otherwise be expiry.
    #[test]
    fn heartbeat_keeps_lease_held() {
        let dir = TempDir::new();
        let ttl = 0.5_f64;
        let owner1 = DrainLease::with_ttl(dir.path(), "encode", "owner-1".to_string(), ttl);
        let owner2 = DrainLease::with_ttl(dir.path(), "encode", "owner-2".to_string(), ttl);

        assert!(owner1.try_acquire(T0));

        // Heartbeat at T0 + 0.3 s (within TTL from T0, but past half).
        let t1 = T0 + 0.3;
        owner1.heartbeat(t1);

        // At T0 + 0.7 s the original heartbeat (T0) would have expired,
        // but the refreshed heartbeat (t1 = T0+0.3) is still within TTL.
        let t2 = T0 + 0.7; // t2 - t1 = 0.4 s < 0.5 s TTL
        assert!(!owner2.try_acquire(t2));
        assert!(owner2.is_held_by_other(t2));
    }

    /// Two different stream keys yield independent leases — both acquirable
    /// simultaneously. This is the key behavior for concurrent encode+dreaming
    /// drainers.
    #[test]
    fn independent_streams_both_acquirable() {
        let dir = TempDir::new();
        let encode  = DrainLease::new(dir.path(), "encode",   "owner-enc".to_string());
        let dreaming = DrainLease::new(dir.path(), "dreaming", "owner-drm".to_string());

        // Both streams can be acquired at the same time by different owners.
        assert!(encode.try_acquire(T0));
        assert!(dreaming.try_acquire(T0));

        // Each holder does not see the other stream as "held by other".
        assert!(!encode.is_held_by_other(T0));   // owner-enc holds "encode"
        assert!(!dreaming.is_held_by_other(T0)); // owner-drm holds "dreaming"

        // A third party on the encode stream sees it held.
        let observer = DrainLease::new(dir.path(), "encode", "observer".to_string());
        assert!(observer.is_held_by_other(T0));
        assert!(!observer.try_acquire(T0));
    }

    /// Release frees the lease immediately (not after TTL).
    #[test]
    fn release_frees_lease_immediately() {
        let dir = TempDir::new();
        let owner1 = DrainLease::new(dir.path(), "encode", "owner-1".to_string());
        let owner2 = DrainLease::new(dir.path(), "encode", "owner-2".to_string());

        assert!(owner1.try_acquire(T0));
        owner1.release();

        // Immediately after release, owner2 can acquire.
        assert!(owner2.try_acquire(T0));
    }

    /// Release by a non-holder is a no-op and does not remove the lease file.
    #[test]
    fn release_by_non_holder_is_noop() {
        let dir = TempDir::new();
        let owner1    = DrainLease::new(dir.path(), "encode", "owner-1".to_string());
        let interloper = DrainLease::new(dir.path(), "encode", "interloper".to_string());

        assert!(owner1.try_acquire(T0));
        interloper.release(); // no-op — interloper doesn't hold it

        // owner1 still holds it
        assert!(interloper.is_held_by_other(T0));
    }

    /// `is_held_by_other` returns false when no lease file exists.
    #[test]
    fn is_held_by_other_false_when_absent() {
        let dir = TempDir::new();
        let lease = DrainLease::new(dir.path(), "encode", "owner-a".to_string());
        assert!(!lease.is_held_by_other(T0));
    }

    /// The heartbeat interval constant is less than the TTL constant — a
    /// continuously-heartbeating drainer never lets its lease expire.
    #[test]
    fn heartbeat_interval_less_than_ttl() {
        assert!(DRAIN_LEASE_HEARTBEAT_SECS < DRAIN_LEASE_TTL_SECS);
    }

    /// The two independent stream lease files have distinct paths on disk.
    #[test]
    fn stream_lease_files_have_distinct_paths() {
        let dir = TempDir::new();
        let encode   = DrainLease::new(dir.path(), "encode",   "owner".to_string());
        let dreaming = DrainLease::new(dir.path(), "dreaming", "owner".to_string());
        assert_ne!(encode.lease_path, dreaming.lease_path);
        assert!(encode.lease_path.to_str().unwrap().contains("encode.drain.lease"));
        assert!(dreaming.lease_path.to_str().unwrap().contains("dreaming.drain.lease"));
    }
}
