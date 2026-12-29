// decode_job: reads a job file by the wire rule (QUEUEKIT_SPEC § 6 Decode, C-8, C-9).

use super::{base64url_decode, Job, JobId, StreamId, HLC};

/// Decode a job file (QUEUEKIT_SPEC § 6 Decode, C-8, C-9), refusing with
/// `serde_json::Error` any file that does not decode; a caller that uses `?`
/// gets `QueueError::DecodingFailed` through `From`, and the Filesystem drains
/// retire the file to done/ (B-6).
/// - The first of duplicate keys wins, at every level (`wire_read`).
/// - Integer fields are read from their source text, exactly or not at all:
///   never truncated, `priority` 64-bit (`wire_read::read_int`; fixture
///   integer_field_number_forms.tsv).
/// - A `payload` that is not base64url is refused, never read as empty (I-6).
/// - `extensions` is required and an object, never read as an empty map
///   (I-6) (`wire_read::read_extensions`).
/// - A file nested deeper than 512, or holding an object with two keys equal
///   under Unicode NFC but written differently, is refused anywhere in it
///   (`wire_read::scan`).
/// - An integer-written `-0` in `extensions` reads as the integer 0.
pub fn decode_job(bytes: &[u8]) -> Result<Job, serde_json::Error> {
    use crate::wire_read::{read_extensions, read_int, read_str, scan, RawObject, MAX_NESTING};
    use serde::de::Error as DeError;
    // The nesting bound and the NFC-equal key refusal; `-0` paths are the
    // extensions reader's own scan, so none are recorded here.
    scan(bytes, MAX_NESTING, false)?;
    let obj = RawObject::parse_slice(bytes)?;
    let id = JobId(read_str(obj.get("id"), "id")?);
    let stream_id = StreamId(read_str(obj.get("stream_id"), "stream_id")?);
    let sa_raw = obj.get("submitted_at")
        .ok_or_else(|| serde_json::Error::custom("missing 'submitted_at'"))?;
    let sa = RawObject::parse(sa_raw.get())
        .map_err(|_| serde_json::Error::custom("non-object 'submitted_at'"))?;
    let node = read_int(sa.get("node_id"), "submitted_at.node_id", 0..=u32::MAX as i64)?;
    let hlc = HLC {
        physical_time: read_int(sa.get("physical_time"), "submitted_at.physical_time", i64::MIN..=i64::MAX)?,
        logical_count: read_int(sa.get("logical_count"), "submitted_at.logical_count",
                                i32::MIN as i64..=i32::MAX as i64)? as i32,
        node_id: node as u32 as i32,
    };
    let priority = read_int(obj.get("priority"), "priority", i64::MIN..=i64::MAX)?;
    let payload_str = read_str(obj.get("payload"), "payload")?;
    let payload = base64url_decode(&payload_str)
        .ok_or_else(|| serde_json::Error::custom("'payload' is not base64url"))?;
    let extensions = read_extensions(obj.get("extensions"))?;
    Ok(Job { id, stream_id, submitted_at: hlc, priority, payload, extensions })
}
