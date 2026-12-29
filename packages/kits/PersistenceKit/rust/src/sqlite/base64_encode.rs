//! Standard base64 with padding, for bytes inside array JSON.

/// Minimal base64 encoder (RFC 4648 § 4, no line breaks).
///
/// Encodes raw `Blob` bytes inside the TypedValue array JSON. PersistenceKit
/// carries no base64 dependency; the encoder is small and standards-conformant.
/// Only the encode direction is needed: there is no `ColumnType::Array` to hint
/// the read side.
pub(super) fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = if chunk.len() > 1 { chunk[1] as usize } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as usize } else { 0 };
        out.push(TABLE[(b0 >> 2) & 0x3F]);
        out.push(TABLE[((b0 << 4) | (b1 >> 4)) & 0x3F]);
        out.push(if chunk.len() > 1 { TABLE[((b1 << 2) | (b2 >> 6)) & 0x3F] } else { b'=' });
        out.push(if chunk.len() > 2 { TABLE[b2 & 0x3F] } else { b'=' });
    }
    // SAFETY: TABLE contains only ASCII bytes; output is always valid UTF-8.
    unsafe { String::from_utf8_unchecked(out) }
}
