// dataset_signatures/byte_helpers.rs — big-endian integer and length-prefixed
// string appenders the preimage builders share.

pub(super) fn append_u32_be(out: &mut Vec<u8>, v: u32) {
    out.push((v >> 24) as u8);
    out.push((v >> 16) as u8);
    out.push((v >> 8) as u8);
    out.push(v as u8);
}

pub(super) fn append_u64_be(out: &mut Vec<u8>, v: u64) {
    out.push((v >> 56) as u8);
    out.push((v >> 48) as u8);
    out.push((v >> 40) as u8);
    out.push((v >> 32) as u8);
    out.push((v >> 24) as u8);
    out.push((v >> 16) as u8);
    out.push((v >> 8) as u8);
    out.push(v as u8);
}

pub(super) fn append_i64_be(out: &mut Vec<u8>, v: i64) {
    append_u64_be(out, v as u64);
}

/// Append a u32-BE length prefix followed by the string's UTF-8 bytes.
pub(super) fn append_length_prefixed_utf8(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    append_u32_be(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}
