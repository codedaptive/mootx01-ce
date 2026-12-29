//! `SetupChallenge`: the setup-control port's proof object. The daemon
//! writes a fresh random value to `manager-lane-setup.challenge` with the
//! owner-only writer, so only a process that can read the daemon's
//! owner-only files can present it back. Nothing here logs the value.

use super::constant_time_equal::constant_time_equal;
use super::manager_lane_file_error::ManagerLaneFileError;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::write_owner_only_atomically::write_owner_only_atomically;
use crate::community::encode_base64::encode_base64url;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

/// Holds at most one challenge, in memory, beside its file.
pub struct SetupChallenge {
    path: PathBuf,
    random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync>,
    held: Mutex<Option<Held>>,
}

/// The challenge text (base64url) and when it was written.
struct Held {
    value: String,
    created: SystemTime,
}

impl SetupChallenge {
    /// The challenge file's name, in the community-daemon folder beside the
    /// verifier file.
    pub const FILE_NAME: &'static str = "manager-lane-setup.challenge";
    /// A challenge is 32 random bytes (256 bits).
    pub const BYTES: usize = 32;
    /// A challenge lapses 10 seconds after it was written.
    pub const LIFETIME: Duration = Duration::from_secs(10);

    /// The state for the challenge file in `directory` (`mootx01 serve` passes
    /// `community_layout_dir()` through manager_lane_run.rs), drawing from `random`: that many bytes, or
    /// fewer when randomness is unavailable (`os_random_bytes` is of that
    /// form). A challenge file left by an earlier run is removed: no value is
    /// held for it, and a stale file must not look live.
    pub fn new(directory: &Path, random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync>) -> Result<Self, ManagerLaneFileError> {
        let state = Self { path: directory.join(Self::FILE_NAME), random, held: Mutex::new(None) };
        state.remove_file()?;
        Ok(state)
    }

    /// Writes a fresh challenge, created at `now`, and holds it, replacing
    /// any earlier one. The earlier value is dropped first, in the same
    /// locked step, so a failed issue leaves no challenge that would be
    /// accepted. A short random draw or a failed write refuses
    /// `Unavailable`.
    pub fn issue(&self, now: SystemTime) -> Result<(), ManagerLaneRefusal> {
        let mut held = self.lock();
        *held = None;
        let bytes = (self.random)(Self::BYTES);
        if bytes.len() < Self::BYTES {
            return Err(ManagerLaneRefusal::Unavailable);
        }
        let value = encode_base64url(&bytes[..Self::BYTES]);
        write_owner_only_atomically(&self.path, value.as_bytes()).map_err(|_| ManagerLaneRefusal::Unavailable)?;
        *held = Some(Held { value, created: now });
        Ok(())
    }

    /// True when `presented` equals the held challenge (a constant-time
    /// compare) and less than `LIFETIME` has passed since it was written; a
    /// clock earlier than the write refuses. Every call, right or wrong,
    /// consumes the held value and unlinks the file by name, so a value is
    /// presented at most once.
    pub fn take(&self, presented: &str, now: SystemTime) -> bool {
        let mut held = self.lock();
        let taken = held.take();
        // The answer does not depend on the removal: the value is already
        // dropped from memory, which is what decides every later take.
        let _ = self.remove_file();
        taken.is_some_and(|held| {
            let fresh = now.duration_since(held.created).is_ok_and(|elapsed| elapsed < Self::LIFETIME);
            constant_time_equal(presented.as_bytes(), held.value.as_bytes()) && fresh
        })
    }

    /// Unlinks the challenge file by name (a link is removed, never its
    /// target). A file already gone is the state wanted.
    fn remove_file(&self) -> Result<(), ManagerLaneFileError> {
        match fs::remove_file(&self.path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(ManagerLaneFileError::io("remove", &error)),
            _ => Ok(()),
        }
    }

    /// The held state, locked; a poisoned lock is taken as it is.
    fn lock(&self) -> MutexGuard<'_, Option<Held>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Says whether a challenge is held, never its value.
impl fmt::Debug for SetupChallenge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupChallenge").field("path", &self.path).field("held", &self.lock().is_some()).finish_non_exhaustive()
    }
}
