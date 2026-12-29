use rusqlite::types::ValueRef;

/// Appends the bytes one column value contributes to its table digest, per
/// ESTATEENCRYPTION_SPEC § 10.1 "Values". The first byte is the tag, equal to
/// the SQLite storage class: 0x01 INTEGER is the i64 as 8 bytes big-endian
/// (two's complement); 0x02 REAL is the IEEE-754 binary64 bit pattern as 8 bytes
/// big-endian, so 0.0 and -0.0 differ; 0x03 TEXT and 0x04 BLOB are the byte
/// length as u64 big-endian, then the raw bytes; 0x05 NULL is the tag alone.
/// The caller adds the 0x1f column separator.
pub(crate) fn encode_value(out: &mut Vec<u8>, value: ValueRef<'_>) {
    match value {
        ValueRef::Null => out.push(0x05),
        ValueRef::Integer(v) => {
            out.push(0x01);
            out.extend_from_slice(&v.to_be_bytes());
        }
        ValueRef::Real(v) => {
            out.push(0x02);
            out.extend_from_slice(&v.to_bits().to_be_bytes());
        }
        ValueRef::Text(v) => encode_length_framed(out, 0x03, v),
        ValueRef::Blob(v) => encode_length_framed(out, 0x04, v),
    }
}

/// Appends a TEXT or BLOB value: its tag, its byte length as u64 big-endian,
/// then its raw bytes. The length makes the payload self-delimiting, so a 0x1f
/// or 0x1e byte inside the payload cannot be read as a terminator.
fn encode_length_framed(out: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
    out.push(tag);
    out.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    out.extend_from_slice(bytes);
}
