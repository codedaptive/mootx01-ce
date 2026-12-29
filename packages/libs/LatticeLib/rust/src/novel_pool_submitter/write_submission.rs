// novel_pool_submitter/write_submission.rs — write_submission, one submission written atomically into the pool.

use crate::novel_token_cache::PoolSubmission;
use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::path::Path;
use std::time::SystemTime;

// ─── Internal: write one submission ──────────────────────────────────────────

/// Maximum pool files before new submissions are discarded.
const MAX_POOL_FILES: usize = 500;

/// Atomically writes `submission` as a JSON file inside `dir`.
/// Called from the submitter closure — fire-and-forget; never panics.
pub(super) fn write_submission(submission: &PoolSubmission, dir: &Path, now: SystemTime) {
    // Enforcement point for the trusted-location rule: refuse a relative target
    // however the submitter was built, including `local_dir_submitter` called
    // directly. Pool files carry plaintext novel tokens; a relative dir resolves
    // against the process CWD, which the process does not own.
    if !dir.is_absolute() {
        eprintln!("novel pool: refusing relative pool dir {:?}; submission discarded", dir);
        return;
    }
    // Create the directory if it does not exist yet.
    if let Err(e) = fs::create_dir_all(dir) {
        eprintln!("novel pool: cannot create pool dir {:?}: {}", dir, e);
        return;
    }
    // Cap check: count successfully read, non-dot-prefixed entries, including
    // directories. Skip dot-prefixed entries so leftover atomic-write temp files
    // (`.<dest>.tmp-<pid>-<n>` from `pool_reducer::write_atomic`) do not hold the
    // pool at the cap; Swift also skips dot-prefixed entries and, on Apple
    // platforms, entries carrying the hidden file flag.
    if let Ok(entries) = fs::read_dir(dir) {
        let count = entries
            .filter_map(Result::ok)
            .filter(|e| e.file_name().as_encoded_bytes().first() != Some(&b'.'))
            .count();
        if count >= MAX_POOL_FILES {
            eprintln!(
                "novel pool: {} files at cap ({}); discarding submission until reducer drains",
                count, MAX_POOL_FILES
            );
            return;
        }
    }
    // as_millis floors fractional milliseconds. Clamp its u128 result before
    // narrowing so every epoch field stays within the 13-digit filename width.
    let ms = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(9_999_999_999_999_u128) as u64;
    // RandomState supplies randomness without an external crate (C-1 doctrine).
    // Take its low 32 bits per call so equal clocks get independent 8-hex suffixes,
    // matching the other port's UUID prefix rather than reusing the clock value.
    let suffix = RandomState::new().build_hasher().finish() as u32;
    let name = format!("pool_{:013}_{:08x}.json", ms, suffix);
    let dest = dir.join(&name);

    match serde_json::to_vec_pretty(submission) {
        Err(e) => {
            eprintln!("novel pool: serialise failed: {}", e);
        }
        Ok(data) => {
            if let Err(e) = crate::pool_reducer::write_atomic(&dest, &data) {
                eprintln!("novel pool: write {:?} failed: {}", dest, e);
            }
            // Success path: no log spam on the hot path. Errors get printed.
        }
    }
}
