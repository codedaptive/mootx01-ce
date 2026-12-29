// decode_key: a JSON key's text with its escapes decoded, for `scan`.

/// A key's text with its escapes decoded. A lone surrogate escape, a bad
/// escape or bytes that are not UTF-8 stand as U+FFFD; serde_json refuses
/// such a key where it is read.
pub(super) fn decode_key(body: &[u8]) -> String {
    if !body.contains(&b'\\') {
        return String::from_utf8_lossy(body).into_owned();
    }
    let hex = |at: usize| -> Option<u32> {
        let h = body.get(at..at + 4)?;
        u32::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()
    };
    let mut out: Vec<u8> = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        if body[i] != b'\\' {
            out.push(body[i]);
            i += 1;
            continue;
        }
        let plain = match body.get(i + 1) {
            Some(b'"') => Some(b'"'),
            Some(b'\\') => Some(b'\\'),
            Some(b'/') => Some(b'/'),
            Some(b'b') => Some(0x08),
            Some(b'f') => Some(0x0C),
            Some(b'n') => Some(b'\n'),
            Some(b'r') => Some(b'\r'),
            Some(b't') => Some(b'\t'),
            _ => None,
        };
        if let Some(c) = plain {
            out.push(c);
            i += 2;
            continue;
        }
        if body.get(i + 1) != Some(&b'u') {
            out.extend_from_slice("\u{FFFD}".as_bytes());
            i += 2;
            continue;
        }
        let Some(mut scalar) = hex(i + 2) else {
            out.extend_from_slice("\u{FFFD}".as_bytes());
            i += 2;
            continue;
        };
        i += 6;
        if (0xD800..=0xDBFF).contains(&scalar) && body.get(i) == Some(&b'\\') && body.get(i + 1) == Some(&b'u') {
            if let Some(low) = hex(i + 2).filter(|l| (0xDC00..=0xDFFF).contains(l)) {
                scalar = 0x10000 + ((scalar - 0xD800) << 10) + (low - 0xDC00);
                i += 6;
            }
        }
        let c = char::from_u32(scalar).unwrap_or('\u{FFFD}');
        let mut buf = [0u8; 4];
        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    }
    String::from_utf8_lossy(&out).into_owned()
}
