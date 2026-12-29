// base64url_decode: base64url, padding optional (RFC 4648 §5; QUEUEKIT_SPEC I-6).

/// Decode a base64url string (RFC 4648 §5), padding optional, or `None`
/// when it is not one (QUEUEKIT_SPEC I-6): a byte outside the alphabet (the
/// standard `+` and `/` are accepted too, with the same values as `-` and
/// `_`), `=` anywhere but the end or beyond
/// what completes the final 4-character group, or an unpadded length 1 more
/// than a multiple of 4. Unused low bits of the last character are ignored.
/// Pinned by the shared fixture
/// Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv.
pub fn base64url_decode(s: &str) -> Option<Vec<u8>> {
    let bytes = s.as_bytes();
    let body = bytes.iter().rposition(|&b| b != b'=').map_or(0, |i| i + 1);
    let padding = bytes.len() - body;
    // Remainder 1 cannot hold a whole byte; padding may only complete the
    // final group (2 after a remainder of 2, 1 after 3, none after 0).
    let remainder = body % 4;
    if remainder == 1 || padding > (4 - remainder) % 4 {
        return None;
    }
    let mut out: Vec<u8> = Vec::with_capacity(body * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for &c in &bytes[..body] {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        } as u32;
        // At most 12 bits are pending (6 + 6 before a byte is taken), so the
        // accumulator keeps only those and cannot overflow.
        acc = ((acc << 6) | v) & 0xfff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}
