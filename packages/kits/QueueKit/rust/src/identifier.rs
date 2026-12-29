// Identifier validation shared by every backend and the drain lease
// (QUEUEKIT_SPEC § 6, invalid identifier).

use crate::error::QueueError;
use crate::job::{Job, StreamId};

/// Validates that `id` is a safe single filesystem path component.
///
/// An identifier used to build a queue path (stream_id, job id, or any
/// caller-influenced component) must not contain characters that could
/// escape the queue root via path traversal. Specifically, rejects:
///   - empty strings
///   - "." or ".." (dot directory components)
///   - '/' or '\' (POSIX and Windows path separators)
///   - ASCII control characters 0x00–0x1F and 0x7F
///
/// Legitimate identifiers — 32-char hex job ids, stream names like "encode"
/// or "dreaming" — all pass. Returns `Err(QueueError::InvalidIdentifier)` on
/// rejection. Carries no length bound: `complete` runs it alone, so a job
/// already in the queue is never refused by its id's length.
pub(crate) fn validate_identifier(id: &str) -> Result<(), QueueError> {
    if id.is_empty() {
        return Err(QueueError::InvalidIdentifier(
            "empty identifier".to_string()));
    }
    if id == "." || id == ".." {
        return Err(QueueError::InvalidIdentifier(
            format!("dot component: {:?}", id)));
    }
    for ch in id.chars() {
        if ch == '/' || ch == '\\' {
            return Err(QueueError::InvalidIdentifier(
                format!("path separator in {:?}", id)));
        }
        let v = ch as u32;
        if v <= 0x1F || v == 0x7F {
            return Err(QueueError::InvalidIdentifier(
                format!("control character in {:?}", id)));
        }
    }
    Ok(())
}

/// The longest stream id plus job id, in UTF-8 bytes together, that any
/// backend accepts at write (QUEUEKIT_SPEC § 6, invalid identifier).
///
/// It is what the Filesystem backend's longest name, the claim name
/// `claim/<32 hex>-<HLC>-<stream>-<job id>`, leaves under NAME_MAX (255):
/// 255 - 33 (claim prefix) - 43 (HLC) - 2 (two hyphens) = 177. The HLC is
/// counted at the 43 characters its field types allow (`i64::MIN` at 20,
/// `i32::MIN` at 11, the unsigned node id at 10, two hyphens), not the 36 a
/// clock value renders at. NAME_MAX is 255 bytes on ext4 and 255 UTF-16 code
/// units on APFS; no scalar takes fewer UTF-8 bytes than UTF-16 units, so a
/// UTF-8 byte bound holds on both. The PersistenceKit backend builds no file
/// name from an id and applies the same bound, so a job is valid on every
/// backend or on none.
pub const MAX_CLAIM_IDENTIFIER_UTF8_BYTES: usize = 177;

/// The longest stream id, in UTF-8 bytes, that
/// `QueueCheckpointStore::acquire_drain_lease` accepts: the combined bound
/// less the one byte of the shortest job id, so the lease takes exactly the
/// streams a write can carry. The lease temp name
/// `.<stream>.drain.lease.tmp.pid-<pid>-<UUID>` is at most S + 69 bytes (one
/// byte per sanitised scalar, a 10-digit pid, a 36-character UUID): 245 at
/// this bound, inside NAME_MAX.
pub const MAX_STREAM_ID_UTF8_BYTES: usize = MAX_CLAIM_IDENTIFIER_UTF8_BYTES - 1;

/// A stream id as the drain lease accepts it: a safe path component of at
/// most [`MAX_STREAM_ID_UTF8_BYTES`] UTF-8 bytes (`str::len` is the UTF-8
/// byte count).
pub(crate) fn validate_stream_id(stream: &StreamId) -> Result<(), QueueError> {
    validate_identifier(&stream.0)?;
    if stream.0.len() > MAX_STREAM_ID_UTF8_BYTES {
        return Err(QueueError::InvalidIdentifier(format!(
            "longer than {MAX_STREAM_ID_UTF8_BYTES} UTF-8 bytes ({}): {:?}",
            stream.0.len(), stream.0)));
    }
    Ok(())
}

/// A job's stream id and job id, as every backend checks them at write
/// before any storage mutation: each a safe path component, the two together
/// at most [`MAX_CLAIM_IDENTIFIER_UTF8_BYTES`] UTF-8 bytes.
pub(crate) fn validate_job_identifiers(job: &Job) -> Result<(), QueueError> {
    validate_identifier(&job.stream_id.0)?;
    validate_identifier(&job.id.0)?;
    let (stream_len, job_len) = (job.stream_id.0.len(), job.id.0.len());
    if stream_len + job_len > MAX_CLAIM_IDENTIFIER_UTF8_BYTES {
        return Err(QueueError::InvalidIdentifier(format!(
            "stream id ({stream_len} UTF-8 bytes) plus job id ({job_len}) longer than \
             {MAX_CLAIM_IDENTIFIER_UTF8_BYTES} UTF-8 bytes, stream {:?}: {:?}",
            job.stream_id.0, job.id.0)));
    }
    Ok(())
}
