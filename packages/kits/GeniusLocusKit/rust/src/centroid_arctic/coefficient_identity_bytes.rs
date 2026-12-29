// centroid_arctic/coefficient_identity_bytes.rs — the bytes every per-source lane revision hashes.
/// The UTF-8 bytes every per-source revision of a lane hashes: each coefficient's IEEE-754 bit
/// pattern in decimal, comma-joined across the lane's rows in order. Byte for byte the text of
/// `rows.flat_map(|r| r.iter().map(|v| v.to_bits().to_string())).collect::<Vec<_>>().join(",")`,
/// which stored revisions are computed over, written digit by digit instead of through
/// a String per value (a 384-dim lane is thousands of values per source).
pub(crate) fn coefficient_identity_bytes<'a>(rows: impl IntoIterator<Item = &'a [f32]>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut digits = [0u8; 10];
    let mut first = true;
    for row in rows {
        out.reserve(row.len() * 11);
        for value in row {
            if !first { out.push(b','); }
            first = false;
            let mut bits = value.to_bits();
            if bits == 0 { out.push(b'0'); continue; }
            let mut n = 0;
            while bits > 0 { digits[n] = (bits % 10) as u8 + b'0'; bits /= 10; n += 1; }
            while n > 0 { n -= 1; out.push(digits[n]); }
        }
    }
    out
}
